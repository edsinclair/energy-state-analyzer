# Complex Condition (ESA023)

Flags one boolean expression that combines more `&&` / `||` operators than a reader can hold in mind at once.

## What it flags

The measure is the operators of a single expression. Parentheses and negations are transparent, so `(a && b) || c` is one expression of two operators; a call, a lambda, or any other construct holds an expression of its own, so an expression inside an argument or a nested callable is counted on its own. The weight is the operators of the expression, plus one when it mixes `&&` with `||`: a mixed expression is the harder one to read, so it is reported one operator earlier than a run of one operator.

| Code | Severity |
| --- | --- |
| A mixed expression of three to six operators | medium |
| A mixed expression of seven or more operators | high |
| A single-operator run of four to seven operators | low |
| A single-operator run of eight or more operators | medium |

One finding per expression, reported at the expression's outermost operator, with the operand count and the operators involved. A chain of operators is one finding, not one per operator.

Cognitive complexity adds one per run of like operators, and cyclomatic complexity counts each operator against the whole callable; this rule measures one expression, so the three answer different questions and one expression is reported once here.

## Example

```python
# flagged: three operators, but a mix, so the weight is four
return ready and enabled or urgent and ready

# flagged: four operators of one kind
return first and second and third and fourth and fifth

# clean: three operators of one kind is not over the bar
return first and second and third and fourth

# clean: two operators, mixed or not
return first and second or third
```

## What it does not flag

- A run of three or fewer operators of one kind, or a mixed expression of two or fewer operators.
- An expression a call or a nested callable separates from a larger one; each is counted on its own.
- The strict `and` and `or` of Erlang: they do not short-circuit, so they are not boolean operators and an expression of them reports nothing.

## Syntax the rule does not read yet

The rule counts the `&&`/`||` operators a language uses for boolean conditions. A few constructs
that read as boolean conditions to a person are not those operators, so the rule does not see them
yet:

- C# pattern combinators: in `s is 'a' or 'b'` the `or` joins patterns, and is not a boolean operator.
- Kotlin's infix `and` and `or`: `a and b` calls a function named `and`, not the `&&` operator.
- Erlang guard commas: `f(X) when X > 0, X < 10 -> ok` separates guard conditions with `,`.
- Conditions inside Rust macros: the body of `check!(a && b && c)` is a macro's tokens, not code the rule parses.

## Configuration

On by default. Switch it off with `--disable complex-condition`, or with `energyStateAnalyzer.complexCondition.enabled` in VS Code. The thresholds are the `complexCondition` section of `.esaconfig.json`: `mediumThreshold` (default `3`) is the weighted operator count a finding must exceed, and `highThreshold` (default `7`) is the count above which the finding reaches its top severity.
