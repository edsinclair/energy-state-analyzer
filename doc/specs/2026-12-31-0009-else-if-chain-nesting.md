# Count an `else if` chain as one nesting level

**Ticket:** 0009 (Obsidian vault, `energy-state-analyzer/tickets/0009-else-if-chain-counts-as-nesting.md`)
**Goal:** The nesting rule treats a flat `else if` chain as one level in every supported language, so it stops reporting code that is not deeply nested.
**Amend-grant:** every later spec amendment in this flow (corrected facts, paths, verification lines, and scope, acceptance-criteria, or public-contract edits alike) applies without asking; only a redraw (changed problem statement, component added, removed, or re-bounded) still stops for you, and the grant never stands in for a spec approval.
**Engine:** waves
**Predecessor:** none

## Problem

The excessive-nesting rule (`crates/esa-core/src/detectors/nesting.rs`) adds a level for every control node on the way down the syntax tree. In C++, C#, JavaScript, TypeScript, Kotlin and Rust, the `if` of an `else if` sits inside the `else` of the `if` before it, so each link of a chain adds a level. A seven-branch chain inside one loop gives two medium and two high findings, although no branch is deeper than the others.

Facts the design rests on, each checked against the code, parse trees or a run of the analyzer at `6545f1d`:

- The seven-branch chain gives four nesting findings in each of the six languages, and in TSX. The same chain written with braced `else { if }` also gives four. Python `elif` and Ruby `elsif` chains give none.
- `languages/cognitive_syntax.rs` already has a private position test, `is_else_if`: the node's parent is an `else_clause`, or the node is the first one after the `else` keyword of a conditional. A braced `else { if }` has a block in between, so the test rejects it. A comment between `else` and `if` does not change the answer.
- That position test alone also accepts a loop directly after `else`. Cognitive complexity pairs it with a check that the node is itself a conditional.
- In F#, `elif` and one-line `else if` both parse as `elif_expression`, a direct child of the first `if_expression`. Both kinds add a nesting level today, so a chain does not grow with its length, but the body of an `elif` is measured one level deeper than the body of the first branch. F# has a milder form of the same bug.
- In F#, `else` alone with an `if` indented on the next line parses as an `if_expression` directly after `else`. The nesting rule counts it as a level today. The shared position test accepts it, so cognitive complexity scores it as flat.
- Two more F# forms also parse as an `if_expression` after `else` and count a level today: `else` followed by `if` on the next line without further indentation, and a one-line `else (* c *) if`.
- Only `detectors/nesting.rs` reads the adapter fields `nesting_control_kinds` and `flat_nesting_kinds`. The WebAssembly modules reuse the same core, and the extension's F# code computes no nesting.
- Two existing helpers do not fit. The adapter field `else_if_branches` returns nothing for the brace languages, and `branch_syntax::chain_branches` treats the indented F# form as an `else if`.

Not known, and not needed for the design: how many of the 284 nesting findings in the eight work pull requests come from this bug.

Framing: kept - the cause is as the ticket states, and the position test to share already exists.

## Acceptance criteria

Ticket 0009, checkbox list, rows verbatim:

- [ ] A seven-branch `else if` chain inside one loop gives no nesting finding in C++, C#, JavaScript, TypeScript, Kotlin and Rust
  in-scope
- [ ] F# (`elif` and `else if`) is checked, and fixed if it has the same bug
  in-scope
- [ ] Python `elif` and Ruby `elsif` behave as before
  in-scope
- [ ] A braced `else { if (...) ... }` still counts as a level, as in the cognitive complexity rule
  in-scope
- [ ] Code nested inside a branch of the chain is measured from the chain's own level, and the same in each branch
  in-scope
- [ ] Unit tests cover each language above; today the tests in `nesting.rs` parse only Python
  in-scope
- [ ] `docs/detectors/excessive-nesting.md` says how `else if` is counted
  in-scope
- [ ] `just parity-bless` is run and its diff reviewed: only nesting findings, and the scores that follow from them, change
  in-scope

## Legs

### Leg: edsinclair/energy-state-analyzer

branch: fix/else-if-chain-nesting
contract:

- create: git worktree add .worktrees/`<name>` -b `<branch>`
- home: .worktrees/`<name>`
- spec-dir: doc/specs
- plan-dir: doc/plans
- verification: just rust-check; just parity; just wasm-parity; just command-line-parity; just md-lint; just analyze

Rules: AGENTS.md
Rules: CLAUDE.md
Rules: docs/architecture.md
Rules: parity/README.md
scope: AC 1, AC 2, AC 3, AC 4, AC 5, AC 6, AC 7, AC 8
design: owns `crates/esa-core/src/detectors/nesting.rs`, `crates/esa-core/src/languages/`, `src/test/fixtures/`, `parity/golden/`, `parity/command-line/`, `docs/detectors/excessive-nesting.md`, `.npmignore` and `.vscodeignore`; the observable outcome is one nesting level per `else if` chain in every supported language.

## Design

### The rule

The nesting detector keeps walking the tree and raising the depth at each control node. A node that is the `if` of an `else if` no longer raises the depth and is never reported itself. The walk still enters it at the depth it was reached with, so its body gets the same depth as the body of the first branch:

```text
for item in items        depth 0
  if a                   depth 1
    while x              depth 2
  else if b              not counted
    while y              depth 2   (3 today)
  else if c              not counted
    while z              depth 2   (4 today)
```

A chain that sits too deep is reported once, at its first `if`.

### Who decides

The language adapter (`LanguageAdapter` in `crates/esa-core/src/languages/mod.rs`) gets one new field, `is_else_if: fn(Node) -> bool`: whether the node is the `if` of an `else if`, which continues its chain instead of nesting in it. It is asked only of nodes in `nesting_control_kinds`.

| Languages | Answer |
| --- | --- |
| C++, C#, Kotlin, Rust, TypeScript (and TSX, JavaScript, JSX, which build on its adapter) | the shared function in `cognitive_syntax.rs` |
| F# | `elif_expression` is not a nesting kind, so the detector never asks about it; an `if_expression` after `else` is answered by the rule in "F# chains" |
| Python, Ruby, Erlang | always no: no node in these trees is an `if` that continues a chain |

### The shared function

`cognitive_syntax.rs` pairs two checks today: the node is a conditional, and the position test accepts it. That pair becomes one public function there, `pub fn is_else_if(node: Node) -> bool`, which includes the conditional check. It replaces the inline pair in both `nested_children` and `flow`, and the five adapters above call it. Cognitive scores do not change in any language. The existing invariant comment on the position test stays.

### F# chains

- `elif` and one-line `else if` stop adding a level: `elif_expression` leaves the kinds that add a nesting level. It stays a decision kind, so cyclomatic complexity does not change.
- An `if` directly after `else` is flat when it is on the same line as that `else` (as in `else (* c *) if`), or on a later line and indented no further than both that `else` and the `if` it continues. The F# `is_else_if` answers yes for both.
- An `if` indented on a later line under its own `else` keeps adding a level, like a braced `else { if }`. Another level of indentation is a nested state and takes more effort to read. A decision comment on the F# adapter's answer records this rule and why it differs from the shared function.

### Moving parts

- Remove: `elif_expression` from the F# kinds that add a nesting level
- Add: the field `is_else_if` on `LanguageAdapter`
- Add: one `is_else_if` line in each full adapter definition (C++, C#, Erlang, F#, Kotlin, Python, Ruby, Rust, TypeScript)
- Add: the public function `is_else_if` in `cognitive_syntax.rs`, called by `nested_children` and `flow` in place of the inline pair
- Add: an F# list of nesting kinds, separate from its decision kinds
- Add: one condition in `detectors/nesting.rs`
- Add: `doc/**` in `.npmignore` and `.vscodeignore`, so that specs do not ship in the npm package or the `.vsix`

Thresholds, messages, settings and the extension's F# code stay as they are.

### Fixtures and golden files

Each existing nesting fixture (C++, C#, F#, Kotlin, Python, Ruby, TypeScript) gets two scenarios, added at the end of the file so that existing line numbers do not move: a flat chain that is clean, and a nested `else` that is flagged. JavaScript and Rust get new nesting fixtures, `src/test/fixtures/javascript/nesting.js` and `src/test/fixtures/rust/nesting.rs`, with the same two scenarios. The F# fixture covers `elif`, one-line `else if`, the indented form, `else` with an unindented `if` on the next line, and one-line `else (* c *) if`. Erlang gets a small new nesting fixture, `src/test/fixtures/erlang/nesting.erl`, with a clean limitation case (it has no `else if`; the guard clauses of one `if` stay one level) and a nested case that is flagged. Its behavior does not change.

The golden files are recorded with `just parity-bless`, and the command-line recordings with `just command-line-parity --bless`, in two commits, so that the second diff shows only what the fix changes:

1. The new fixtures, recorded with the rule as it is today.
2. The fix, with its tests and documentation, recorded again. The diffs of `parity/golden/` and `parity/command-line/` hold only nesting findings and the scores and totals that follow from them. Any other change in them is a defect in the fix.

### Verification

Run locally: `just rust-check` (which runs `cargo test`), `just parity`, `just wasm-parity`, `just command-line-parity`, `just md-lint` and `just analyze`. `just wasm-parity` needs a clang that can emit WebAssembly; Apple's cannot, and Homebrew's LLVM can. No step is paid or uses an external service.

## Integration

- `just parity-bless` is run and its diff reviewed
- `cargo test`, `just rust-check`, `just parity` and `just wasm-parity` pass
  ticket row, not an acceptance criterion: pipeline result

## Errors and edge cases

- `else` and `if` on separate lines, or with a comment between them, are still an `else if` in the brace languages, because the tree is the same.
- A loop, `switch` or `try` directly after `else` still adds a level. So does a Kotlin `if` in the `else ->` branch of a `when`.
- An `esa-ignore: nesting` directive that covered only a flat-chain finding is now reported as unused and should be removed.
- Where the parser cannot read the code and recognizes no `else`, the `if` counts as a level, as today. The change adds no error path.

## Tests

Unit tests are in `crates/esa-core/src/detectors/nesting.rs` unless another place is named.

- A seven-branch chain in a loop gives no finding in C++, C#, JavaScript, TypeScript, Kotlin and Rust - one test per language
- An F# chain gives no finding and the same depth in each branch, with `elif` and with one-line `else if` - F# tests
- An F# `if` indented under its own `else` adds a level - F# test
- An F# chain written with `else` and an unindented `if` on the next line gives no finding - F# test
- An F# chain written with one-line `else (* c *) if` gives no finding - F# test
- Python `elif` and Ruby `elsif` chains give no finding - one test per language
- A braced `else { if }` adds a level in each of the six brace languages - one test per language
- Code in the first, a middle and the last branch gets the same depth - one test each for C++, C#, JavaScript, TypeScript, Kotlin, Rust, Python and Ruby (F# is covered above; Erlang has no `else if`)
- A chain that sits too deep is reported once, at its first `if` - one test
- A loop directly after `else` adds a level - one test
- A Kotlin `if` in the `else ->` branch of a `when` adds a level - Kotlin test
- `else` and `if` separated by a comment are still an `else if` - one test
- Cognitive and cyclomatic scores do not change - existing detector tests and `parity/golden/`
- Unreadable code behaves as today - none: the change does not touch that path
- The documentation describes the rule - none: read in review
- `doc/` is not packaged - none: seen in `npm pack --dry-run`

## Documentation impact

- Feature / user-facing docs introduced: none
- Materially amended existing docs: `docs/detectors/excessive-nesting.md` - how `else if`, `elif`, `elsif`, a braced `else { if }`, the indented F# form, and the unindented and commented F# `else` / `if` forms are counted (major definitions)
- Derived / memory docs invalidated: none

## Out of scope

- Cognitive complexity scoring the indented F# form as flat. It needs its own ticket, because this one allows only nesting findings and their scores to change.
- Offering the fix upstream. Eirik decides that separately.
- Merging the `else if` logic in `branch_syntax.rs` with the shared function.
