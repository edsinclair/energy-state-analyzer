//! # Ruby control flow
//!
//! How Ruby's branches, loops, `rescue` clauses, and blocks are read for cognitive complexity,
//! case dispatch, and error handling.
//!
//! invariant: every kind here is asked of a named node. The grammar gives the keyword token `if`
//! the same kind as the expression it opens, and so for `case`, `while`, `rescue`, and the others;
//! a check of the kind alone counts each construct twice.

use esa_grammars::{Node, NodeKind, ParsedSource};

use super::super::cognitive_syntax::group;
use super::super::dispatch_syntax::{Arm, Dispatch};
use super::super::{CognitiveIncrement, CognitiveStructure, ErrorHandlingRegion, RecoveryBody};
use crate::traversal::{code_children, named_children};

pub const IF: &str = "if";
pub const UNLESS: &str = "unless";
pub const ELSIF: &str = "elsif";
pub const ELSE: &str = "else";
pub const CASE: &str = "case";
pub const CASE_MATCH: &str = "case_match";
pub const WHILE: &str = "while";
pub const UNTIL: &str = "until";
pub const FOR: &str = "for";
pub const RESCUE: &str = "rescue";
pub const IF_MODIFIER: &str = "if_modifier";
pub const UNLESS_MODIFIER: &str = "unless_modifier";
pub const WHILE_MODIFIER: &str = "while_modifier";
pub const UNTIL_MODIFIER: &str = "until_modifier";
pub const RESCUE_MODIFIER: &str = "rescue_modifier";
pub const CONDITIONAL: &str = "conditional";
pub const LAMBDA: &str = "lambda";
pub const BRACE_BLOCK: &str = "block";
pub const DO_BLOCK: &str = "do_block";
const ENSURE: &str = "ensure";
const WHEN: &str = "when";
const IN_CLAUSE: &str = "in_clause";

/// Whether a node is a block passed to a call, in braces or `do … end`.
///
/// decision: the body of a `->` lambda has the kind of a block too, but the lambda around it is
/// the callable; counting both would nest its body twice.
pub fn is_call_block(node: Node) -> bool {
    node.is_named()
        && matches!(node.kind_name(), BRACE_BLOCK | DO_BLOCK)
        && node
            .parent()
            .is_none_or(|parent| parent.kind_name() != LAMBDA)
}

fn fields<'tree>(node: Node<'tree>, names: &[&str]) -> Vec<Node<'tree>> {
    names
        .iter()
        .filter_map(|name| node.child_by_field_name(name))
        .collect()
}

/// The clauses of a `case`, its `else` included.
fn case_clauses(node: Node) -> Vec<Node> {
    named_children(node)
        .into_iter()
        .filter(|part| matches!(part.kind_name(), WHEN | IN_CLAUSE | ELSE))
        .collect()
}

/// Whether an `else` belongs to a conditional, and not to a `case` or a `rescue`.
fn is_conditional_else(node: Node) -> bool {
    node.parent()
        .is_some_and(|parent| matches!(parent.kind_name(), IF | UNLESS | ELSIF))
}

/// What a node adds to cognitive complexity, and which of its parts are nested below it.
///
/// decision: `else` of a `begin` or a method body adds nothing, as a `try`'s does in Python, and
/// `else` of a `case` is one of its arms.
pub fn cognitive_structure<'tree>(
    node: Node<'tree>,
    _parsed: &ParsedSource,
) -> Option<CognitiveStructure<'tree>> {
    use CognitiveIncrement::{Hybrid, Structural};
    use CognitiveStructure::{Closure, Flow};

    if !node.is_named() {
        return None;
    }
    match node.kind_name() {
        IF | UNLESS => Some(Flow(Structural, fields(node, &["consequence"]))),
        ELSIF => Some(Flow(Hybrid, fields(node, &["consequence"]))),
        ELSE if is_conditional_else(node) => Some(Flow(Hybrid, named_children(node))),
        CASE | CASE_MATCH => Some(Flow(Structural, case_clauses(node))),
        CONDITIONAL => Some(Flow(
            Structural,
            fields(node, &["consequence", "alternative"]),
        )),
        WHILE | UNTIL | FOR | RESCUE | IF_MODIFIER | UNLESS_MODIFIER | WHILE_MODIFIER
        | UNTIL_MODIFIER => Some(Flow(Structural, fields(node, &["body"]))),
        RESCUE_MODIFIER => Some(Flow(Structural, fields(node, &["handler"]))),
        LAMBDA => Some(Closure),
        _ if is_call_block(node) => Some(Closure),
        // decision: Ruby's parentheses are statements, so the group reading is the shared one:
        // a comment inside them is not part of the expression.
        "parenthesized_statements" => group(node),
        _ => None,
    }
}

/// The tested expression of a conditional, in any of its forms.
pub fn branch_condition(node: Node) -> Option<Node> {
    const CONDITIONALS: [&str; 6] = [IF, UNLESS, ELSIF, IF_MODIFIER, UNLESS_MODIFIER, CONDITIONAL];
    super::super::branch_syntax::condition_of(node, &CONDITIONALS, "condition")
}

/// The `elsif` clauses of an `if`, which the grammar nests one inside the other.
pub fn else_if_branches(node: Node) -> Vec<Node> {
    let next = |node: Node<'_>| {
        node.child_by_field_name("alternative")
            .filter(|part| part.kind_name() == ELSIF)
            .map(|part| part.id())
    };
    let mut found = Vec::new();
    let mut current = node;
    while next(current).is_some() {
        let Some(clause) = current.child_by_field_name("alternative") else {
            break;
        };
        found.push(clause);
        current = clause;
    }
    found
}

/// The statements a clause runs: those of its `then`, or of an `else` directly.
fn clause_items(clause: Node) -> Vec<Node> {
    if clause.kind_name() == ELSE {
        return code_children(clause);
    }
    clause
        .child_by_field_name("body")
        .map(code_children)
        .unwrap_or_default()
}

/// The arms of a `case`, by value (`when`) or by pattern (`in`).
///
/// decision: a `case` without a subject tests a condition of its own in every `when`, so its arms
/// are guarded: it is an `if`/`elsif` chain and not a lookup.
///
/// decision: a `case`/`in` that nothing matches raises, so only `case`/`when` has a silent
/// unmatched path.
pub fn dispatch<'tree>(node: Node<'tree>, _parsed: &ParsedSource) -> Option<Dispatch<'tree>> {
    if !node.is_named() || !matches!(node.kind_name(), CASE | CASE_MATCH) {
        return None;
    }
    let clauses = case_clauses(node);
    let has_else = clauses.iter().any(|clause| clause.kind_name() == ELSE);
    let has_subject = node.child_by_field_name("value").is_some();
    let arms = clauses
        .into_iter()
        .map(|clause| Arm {
            guarded: clause.child_by_field_name("guard").is_some()
                || (!has_subject && clause.kind_name() != ELSE),
            body: clause_items(clause),
        })
        .collect();
    Some(Dispatch {
        arms,
        has_unmatched_path: !has_else && node.kind_name() == CASE,
    })
}

/// The protected statements and the `rescue` and `ensure` clauses of a `begin`, or of a method or
/// block body that rescues without one.
///
/// decision: the statements of an `else` clause are left out: they run only when nothing was
/// raised, and nothing protects them.
pub fn error_handling_region<'tree>(node: Node<'tree>) -> Option<ErrorHandlingRegion<'tree>> {
    if !node.is_named() || !matches!(node.kind_name(), "begin" | "body_statement") {
        return None;
    }
    let is_recovery = |part: &Node| matches!(part.kind_name(), RESCUE | ENSURE);
    let (clauses, rest): (Vec<Node>, Vec<Node>) =
        code_children(node).into_iter().partition(is_recovery);
    if clauses.is_empty() {
        return None;
    }
    let recovery_bodies = clauses
        .into_iter()
        .map(|clause| {
            let is_cleanup = clause.kind_name() == ENSURE;
            RecoveryBody {
                anchor: clause,
                items: if is_cleanup {
                    code_children(clause)
                } else {
                    clause_items(clause)
                },
                is_cleanup,
            }
        })
        .collect();
    Some(ErrorHandlingRegion {
        anchor: node,
        protected_items: rest
            .into_iter()
            .filter(|part| part.kind_name() != ELSE)
            .collect(),
        recovery_bodies,
    })
}

/// The calls that never come back to the line after them.
const EXIT_CALLS: [&str; 5] = ["abort", "exit", "fail", "raise", "throw"];

/// Whether the right side of a boolean expression leaves: `x or raise`, `render and return`.
///
/// decision: this is how Ruby and Rails write a guard, so it is not an `if` in disguise. It is
/// still a decision for the complexity scores.
pub fn is_guard_exit(node: Node, parsed: &ParsedSource) -> bool {
    let Some(right) = node.child_by_field_name("right") else {
        return false;
    };
    let called = match right.kind_name() {
        "break" | "next" | "redo" | "retry" | "return" => return true,
        "identifier" => Some(right),
        "call" if right.child_by_field_name("receiver").is_none() => {
            right.child_by_field_name("method")
        }
        _ => None,
    };
    called.is_some_and(|name| EXIT_CALLS.contains(&parsed.text_of(name).as_str()))
}

#[cfg(all(test, feature = "ruby"))]
mod tests {
    use crate::detectors::inversion::inversion;
    use crate::detectors::logical_control_flow::logical_control_flow;
    use crate::detectors::test_support::ruby_findings;
    use crate::options::Options;

    #[test]
    fn unless_reads_as_a_conditional() {
        for keyword in ["if", "unless"] {
            let source = format!(
                "def a\n  {keyword} b\n    {keyword} c\n      d\n      e\n    end\n  end\nend\n"
            );
            let found = ruby_findings(inversion, &source, &Options::default());
            assert_eq!(found.len(), 1, "{keyword}");
        }
    }

    #[test]
    fn a_boolean_operator_whose_value_is_dropped_is_control_flow() {
        for source in [
            "def a\n  b && c\n  d\nend\n",
            "def a\n  b or go(1)\n  d\nend\n",
            "a.each do |x|\n  x && go\n  d\nend\n",
        ] {
            let found = ruby_findings(logical_control_flow, source, &Options::default());
            assert_eq!(found.len(), 1, "{source}");
        }
    }

    #[test]
    fn a_boolean_operator_that_leaves_is_a_guard() {
        for exit in [
            "b or raise",
            "b || raise(E, 'x')",
            "b or fail E",
            "b || abort('x')",
            "b or return",
            "b or return false",
            "render(x) and return",
            "b && next",
        ] {
            let source = format!("a.each do |x|\n  {exit}\n  d\nend\n");
            let found = ruby_findings(logical_control_flow, &source, &Options::default());
            assert!(found.is_empty(), "{exit}");
        }
    }

    #[test]
    fn a_boolean_operator_that_is_a_value_is_not() {
        for source in [
            "def a?\n  b? && c?\nend\n",
            "x = b || c\n",
            "def a?\n  b? && c?\nrescue E\n  false\nend\n",
            "def a?\n  b? && c?\nensure\n  d\nend\n",
            "if b && c\n  d\nend\n",
        ] {
            let found = ruby_findings(logical_control_flow, source, &Options::default());
            assert!(found.is_empty(), "{source}");
        }
    }
}
