//! # Complex conditions
//!
//! Reports one boolean expression that combines more `&&` / `||` operators than a reader can
//! hold in mind at once: the operators of a single expression, which cognitive complexity (one
//! per run of like operators) and cyclomatic complexity (one per operator, charged to the whole
//! callable) do not measure. The count follows the same flattening as the cognitive measure:
//! parentheses and negations are transparent, and a nested callable holds an expression of its
//! own.

use esa_grammars::Node;

use super::boolean::{BooleanPart, complex_condition_parts, is_let_chain, negated_operand};
use crate::analyze::Document;
use crate::languages::{BooleanOperator, CognitiveStructure};
use crate::options::Thresholds;
use crate::traversal::{Step, walk};
use crate::violation::{Rule, Severity, Violation};

/// Reports every boolean expression that combines more operators than its threshold allows, at
/// the outermost operator of the expression.
///
/// decision: one finding per expression, reported once at the expression's outermost operator,
/// so a chain of operators is a single finding rather than one per operator. The weight is the
/// operators of the expression plus one when it mixes `&&` with `||`, which reports a mixed
/// expression one operator earlier than a run of one operator and ranks it a step higher: a
/// mixed expression is the harder one to read, while a long run of one operator (a
/// field-by-field equality check) still fires but ranks lower.
pub fn complex_condition(document: &Document) -> Vec<Violation> {
    let language = document.language;
    let thresholds = document.options.complex_condition;
    let mut findings = Vec::new();
    let mut steps = walk(document.parsed.tree().root_node());
    while let Some(step) = steps.next() {
        let Step::Enter(node) = step else { continue };
        if (language.boolean_operator)(node, document.parsed).is_none() && !is_let_chain(node) {
            continue;
        }
        // decision: an operator belongs to a larger expression only when the nearest enclosing
        // construct is another operator, reached through parentheses and negations; a call, a
        // lambda, or any other construct separates the two, so an expression inside an argument
        // or a nested callable is its own expression and is counted on its own.
        if !is_outermost(document, steps.ancestors()) {
            continue;
        }
        let parts = complex_condition_parts(document, node);
        let operators: Vec<BooleanOperator> = parts
            .iter()
            .filter_map(|part| match part {
                BooleanPart::Operator(_, operator) => Some(*operator),
                BooleanPart::Operand(_) => None,
            })
            .collect();
        // An operator with no operand on one side contributes nothing; a degenerate expression
        // reports nothing.
        if operators.is_empty() {
            continue;
        }
        let operands = parts.len() - operators.len();
        let mixed =
            operators.contains(&BooleanOperator::And) && operators.contains(&BooleanOperator::Or);
        let weighted = operators.len() as i64 + i64::from(mixed);
        if weighted <= thresholds.medium {
            continue;
        }
        findings.push(
            Violation::new(
                Rule::ComplexCondition,
                severity_of(weighted, mixed, thresholds),
                document.parsed.start_of(node),
                message(&operators, operands),
            )
            .with_measure(weighted),
        );
    }
    findings
}

/// Whether no enclosing boolean operator claims the expression, walking up through the
/// parentheses and negations around it.
fn is_outermost(document: &Document, ancestors: &[Node]) -> bool {
    for &ancestor in ancestors.iter().rev() {
        if matches!(
            (document.language.cognitive_structure)(ancestor, document.parsed),
            Some(CognitiveStructure::BooleanGroup(_))
        ) || negated_operand(document, ancestor).is_some()
        {
            continue;
        }
        if is_let_chain(ancestor) {
            return false;
        }
        return (document.language.boolean_operator)(ancestor, document.parsed).is_none();
    }
    true
}

/// decision: a mixed expression ranks one step above a single-operator expression of the same
/// weight; both climb to the top severity past the high threshold.
fn severity_of(weighted: i64, mixed: bool, thresholds: Thresholds) -> Severity {
    if weighted > thresholds.high {
        if mixed {
            Severity::High
        } else {
            Severity::Medium
        }
    } else if mixed {
        Severity::Medium
    } else {
        Severity::Low
    }
}

fn message(operators: &[BooleanOperator], operands: usize) -> String {
    let mut spellings: Vec<&'static str> = Vec::new();
    for operator in operators {
        let spelling = spelling(*operator);
        if !spellings.contains(&spelling) {
            spellings.push(spelling);
        }
    }
    let joined = match spellings.as_slice() {
        [one] => (*one).to_string(),
        [first, second] => format!("{first} and {second}"),
        _ => String::new(),
    };
    format!(
        "Complex condition: {} boolean operators ({joined}) join {operands} operands in one \
         expression. Consider naming its parts or splitting the check into smaller conditions.",
        operators.len()
    )
}

fn spelling(operator: BooleanOperator) -> &'static str {
    match operator {
        BooleanOperator::And => "&&",
        BooleanOperator::Or => "||",
    }
}

#[cfg(all_languages)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyze::Document;
    use crate::detectors::test_support::{
        Reported, cpp_findings, csharp_findings, erlang_findings, fsharp_findings,
        javascript_findings, kotlin_findings, python_findings, ruby_findings, rust_findings,
        typescript_findings,
    };
    use crate::languages::adapter_for;
    use crate::options::{Options, Thresholds};
    use crate::violation::Severity;
    use esa_grammars::{Grammar, ParsedSource};

    fn findings(source: &str) -> Vec<crate::detectors::test_support::Reported> {
        python_findings(complex_condition, source, &Options::default())
    }

    fn at(source: &str) -> Reported {
        let found = findings(source);
        assert_eq!(found.len(), 1, "expected one finding in {source:?}");
        found.into_iter().next().expect("one finding")
    }

    #[test]
    fn a_chain_of_four_operators_is_reported() {
        let found = findings("def f(a, b, c, d, e):\n    return a and b and c and d and e\n");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].number(), 4);
    }

    #[test]
    fn a_chain_of_three_operators_is_not_reported() {
        assert!(findings("def f(a, b, c, d):\n    return a and b and c and d\n").is_empty());
    }

    #[test]
    fn a_mixed_chain_is_reported_one_operator_earlier() {
        // Three operators, but mixed, so the weight is four.
        let found = findings("def f(a, b, c, d):\n    return a and b or c and d\n");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].number(), 4);
    }

    #[test]
    fn a_mixed_chain_of_two_operators_is_not_reported() {
        assert!(findings("def f(a, b, c):\n    return a and b or c\n").is_empty());
    }

    #[test]
    fn a_single_finding_covers_a_whole_chain() {
        // One finding at the outermost operator, not one per operator.
        let found =
            findings("def f(a, b, c, d, e):\n    if a and b and c and d and e:\n        pass\n");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
    }

    #[test]
    fn parentheses_do_not_split_an_expression() {
        let found = findings("def f(a, b, c, d):\n    return (a and b) or (c and d)\n");
        assert_eq!(found.len(), 1);
        // Three operators plus the mixed weight.
        assert_eq!(found[0].number(), 4);
    }

    #[test]
    fn a_negated_group_is_part_of_the_expression() {
        // Four operators: two outside the negation and two inside it.
        let found = findings("def f(a, b, c, d, e):\n    return a and b and not (c and d and e)\n");
        assert_eq!(
            found.len(),
            1,
            "expected one finding for a and b and not (c and d and e)"
        );
        assert_eq!(found[0].number(), 4);
    }

    #[test]
    fn a_negated_group_does_not_start_a_second_finding() {
        // One expression: the negated group is part of it, not a condition of its own.
        let found = findings(
            "def f(a, b, c, d, e, g):\n    return a and not (b and c and d and e and g) and b and c and d\n",
        );
        assert_eq!(
            found.len(),
            1,
            "expected one finding, not one per negated group"
        );
    }

    #[test]
    fn a_comment_inside_parentheses_does_not_change_the_result() {
        // A comment is not part of the condition, so it must not split the expression or change
        // its count. The baseline `(a && b) || (c && d)` is one mixed finding of four weight.
        let without = javascript_findings(
            complex_condition,
            "function f(a, b, c, d) {\n    return (a && b) || (c && d);\n}\n",
            &Options::default(),
        );
        let with = javascript_findings(
            complex_condition,
            "function f(a, b, c, d) {\n    return (/* why */ a && b) || (c && d);\n}\n",
            &Options::default(),
        );
        assert_eq!(without.len(), 1, "baseline without the comment");
        assert_eq!(
            with.len(),
            without.len(),
            "a comment must not change the result"
        );
    }

    #[test]
    fn a_rust_let_chain_counts_its_operators() {
        // Five `&&` join the let-condition and five names into one expression, so it is one
        // finding of five operators. The `&&` tokens belong to the `let_chain` node, not to a
        // `binary_expression`, so the boolean splitting has to read the chain itself.
        let found = rust_findings(
            complex_condition,
            "fn check(a: bool, b: bool, c: bool, d: bool, e: bool, g: bool) -> bool {\n    if let Some(x) = a && b && c && d && e && g {\n        true\n    } else {\n        false\n    }\n}\n",
            &Options::default(),
        );
        assert_eq!(found.len(), 1, "expected one finding for the let-chain");
        assert_eq!(found[0].number(), 5);
    }

    #[test]
    fn a_rust_let_chain_with_a_nested_run_counts_the_whole_chain() {
        // The `&&` run before the let-condition is a nested `binary_expression`, but the whole
        // chain is one expression of five operators, reported once — not the inner run alone.
        let found = rust_findings(
            complex_condition,
            "fn check(a: bool, b: bool, c: bool, d: bool, e: bool, g: bool) -> bool {\n    if b && c && d && e && g && let Some(x) = a {\n        true\n    } else {\n        false\n    }\n}\n",
            &Options::default(),
        );
        assert_eq!(found.len(), 1, "expected one finding for the whole chain");
        assert_eq!(found[0].number(), 5);
    }

    #[test]
    fn a_parenthesised_run_and_the_operator_after_it_are_one_expression() {
        // The parenthesised run and the `or` form one expression, so they give one finding at
        // the outermost operator — not one for the group and one for the whole.
        let found = python_findings(
            complex_condition,
            "def f(a, b, c, d, e, g):\n    return (a and b and c and d and e) or g\n",
            &Options::default(),
        );
        assert_eq!(found.len(), 1, "expected exactly one finding");
    }

    #[test]
    fn the_high_threshold_is_read_from_configuration() {
        // A mixed expression of five operators has weight six. Above the default high threshold
        // of seven it is medium; with the high threshold lowered to five it is high. A reading
        // that ignored the configured threshold and hard-coded seven would leave it medium.
        let options = Options {
            complex_condition: Thresholds { medium: 3, high: 5 },
            ..Default::default()
        };
        let found = python_findings(
            complex_condition,
            "def f(a, b, c, d, e, g):\n    return a and b and c and d and e or g\n",
            &options,
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].severity, Severity::High);
    }

    #[test]
    fn the_high_threshold_is_strictly_above() {
        // Weight seven sits at the default high threshold, not above it, so a mixed expression
        // of that weight is medium; weight eight is above it and is high. If the comparison
        // were `>=`, the weight-seven expression would be high too.
        let at = python_findings(
            complex_condition,
            "def check(a, b, c, d, e, f, g):\n    return a and b and c and d and e and f or g\n",
            &Options::default(),
        );
        let above = python_findings(
            complex_condition,
            "def check(a, b, c, d, e, f, g, h):\n    return a and b and c and d and e and f and g or h\n",
            &Options::default(),
        );
        assert_eq!(at.len(), 1, "weight seven is one finding");
        assert_eq!(at[0].severity, Severity::Medium);
        assert_eq!(above.len(), 1, "weight eight is one finding");
        assert_eq!(above[0].severity, Severity::High);
    }

    #[test]
    fn a_nested_callable_holds_its_own_expression() {
        // The outer expression has one operator and reports nothing; the lambda body has four
        // and reports one.
        let found = findings(
            "def f(a, b, c, d, e):\n    g = lambda: a and b and c and d and e\n    return g() and b\n",
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
    }

    #[test]
    fn an_expression_inside_a_call_is_its_own() {
        // The argument holds four operators and reports; the outer expression holds one.
        let found =
            findings("def f(a, b, c, d, e):\n    return check(a and b and c and d and e) and a\n");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
    }

    #[test]
    fn severity_ranks_a_mixed_chain_above_a_single_operator_chain() {
        let mixed = at("def f(a, b, c, d):\n    return a and b or c and d\n");
        let single = at("def f(a, b, c, d, e):\n    return a and b and c and d and e\n");
        assert_eq!(mixed.severity, Severity::Medium);
        assert_eq!(single.severity, Severity::Low);
    }

    #[test]
    fn a_long_single_operator_chain_climbs_to_medium() {
        let names: Vec<String> = (0..9).map(|i| format!("v{i}")).collect();
        let source = format!(
            "def f({}):\n    return {}\n",
            names.join(", "),
            names.join(" and ")
        );
        assert_eq!(at(&source).severity, Severity::Medium);
    }

    #[test]
    fn a_mixed_chain_climbs_to_high_past_the_high_threshold() {
        let names: Vec<String> = (0..8).map(|i| format!("v{i}")).collect();
        // Seven operators, mixed, so the weight is eight and past the high threshold of seven.
        let source = format!(
            "def f({}):\n    return {}\n",
            names.join(", "),
            format!("{} and {} or {}", names[0], names[1], names[2])
                + &names[3..]
                    .iter()
                    .map(|name| format!(" and {name}"))
                    .collect::<String>()
        );
        assert_eq!(at(&source).severity, Severity::High);
    }

    #[test]
    fn the_thresholds_move_the_reported_bar() {
        let source = "def f(a, b, c, d, e):\n    return a and b and c and d and e\n";
        // The weight of four is not above a medium threshold of four.
        let options = Options {
            complex_condition: Thresholds { medium: 4, high: 9 },
            ..Options::default()
        };
        assert!(python_findings(complex_condition, source, &options).is_empty());
        let options = Options {
            complex_condition: Thresholds { medium: 3, high: 9 },
            ..Options::default()
        };
        assert_eq!(
            python_findings(complex_condition, source, &options).len(),
            1
        );
    }

    #[test]
    fn the_flattening_counts_operators_and_operands_in_source_order() {
        let source = "def f(a, b, c, d):\n    return (a and b) or (c and d)\n";
        let parsed = ParsedSource::parse(Grammar::Python, source).unwrap();
        let language = adapter_for(Grammar::Python);
        let document = Document {
            file_name: "module.py",
            source,
            parsed: &parsed,
            language,
            options: &Options::default(),
        };
        // The outermost operator of the file, which the parentheses around each half do not
        // split.
        let mut steps = walk(document.parsed.tree().root_node());
        let root = loop {
            match steps.next() {
                Some(Step::Enter(node)) => {
                    if (language.boolean_operator)(node, document.parsed).is_some()
                        && is_outermost(&document, steps.ancestors())
                    {
                        break node;
                    }
                }
                Some(Step::Leave(_)) => {}
                None => panic!("no boolean operator in {source:?}"),
            }
        };
        let operators: Vec<BooleanOperator> = complex_condition_parts(&document, root)
            .iter()
            .filter_map(|part| match part {
                BooleanPart::Operator(_, operator) => Some(*operator),
                BooleanPart::Operand(_) => None,
            })
            .collect();
        assert_eq!(
            operators,
            vec![
                BooleanOperator::And,
                BooleanOperator::Or,
                BooleanOperator::And
            ]
        );
    }

    #[test]
    fn every_language_reports_a_chain_of_its_own() {
        // Python
        assert_eq!(
            python_findings(complex_condition, PY, &Options::default()).len(),
            1
        );
        // JavaScript
        assert_eq!(
            javascript_findings(complex_condition, JS, &Options::default()).len(),
            1
        );
        // TypeScript
        assert_eq!(
            typescript_findings(complex_condition, TS, &Options::default()).len(),
            1
        );
        // Kotlin
        assert_eq!(
            kotlin_findings(complex_condition, KT, &Options::default()).len(),
            1
        );
        // C#
        assert_eq!(
            csharp_findings(complex_condition, CS, &Options::default()).len(),
            1
        );
        // C++
        assert_eq!(
            cpp_findings(complex_condition, CPP, &Options::default()).len(),
            1
        );
        // Erlang counts `andalso` / `orelse`; the strict `and` / `or` are not boolean operators.
        assert_eq!(
            erlang_findings(complex_condition, ERLANG, &Options::default()).len(),
            1
        );
        // Rust
        assert_eq!(
            rust_findings(complex_condition, RUST, &Options::default()).len(),
            1
        );
        // Ruby
        assert_eq!(
            ruby_findings(complex_condition, RUBY, &Options::default()).len(),
            1
        );
        // F#
        assert_eq!(
            fsharp_findings(complex_condition, FSHARP, &Options::default()).len(),
            1
        );
    }

    #[test]
    fn every_language_sees_through_a_negated_group() {
        // `outer OP outer OP NEG (inner OP inner OP inner)` is one expression of four operators,
        // so it is a single finding. If the negation were an operand boundary the two halves would
        // each fall under the threshold and nothing would be reported.
        // Python
        assert_eq!(
            python_findings(
                complex_condition,
                "def check(a, b, c, d, e):\n    return a and b and not (c and d and e)\n",
                &Options::default()
            )
            .len(),
            1
        );
        // JavaScript
        assert_eq!(
            javascript_findings(
                complex_condition,
                "function check(a, b, c, d, e) {\n    return a && b && !(c && d && e);\n}\n",
                &Options::default()
            )
            .len(),
            1
        );
        // TypeScript
        assert_eq!(
            typescript_findings(
                complex_condition,
                "function check(a: boolean, b: boolean, c: boolean, d: boolean, e: boolean): boolean {\n    return a && b && !(c && d && e);\n}\n",
                &Options::default()
            )
            .len(),
            1
        );
        // Kotlin
        assert_eq!(
            kotlin_findings(
                complex_condition,
                "fun check(a: Boolean, b: Boolean, c: Boolean, d: Boolean, e: Boolean): Boolean {\n    return a && b && !(c && d && e)\n}\n",
                &Options::default()
            )
            .len(),
            1
        );
        // C#
        assert_eq!(
            csharp_findings(
                complex_condition,
                "bool Check(bool a, bool b, bool c, bool d, bool e) {\n    return a && b && !(c && d && e);\n}\n",
                &Options::default()
            )
            .len(),
            1
        );
        // C++
        assert_eq!(
            cpp_findings(
                complex_condition,
                "bool check(bool a, bool b, bool c, bool d, bool e) {\n    return a && b && !(c && d && e);\n}\n",
                &Options::default()
            )
            .len(),
            1
        );
        // Erlang counts `andalso` / `orelse`; its negation is the `not` operator.
        assert_eq!(
            erlang_findings(
                complex_condition,
                "-module(check).\n-export([check/5]).\ncheck(A, B, C, D, E) ->\n    A andalso B andalso not (C andalso D andalso E).\n",
                &Options::default()
            )
            .len(),
            1
        );
        // Rust
        assert_eq!(
            rust_findings(
                complex_condition,
                "fn check(a: bool, b: bool, c: bool, d: bool, e: bool) -> bool {\n    a && b && !(c && d && e)\n}\n",
                &Options::default()
            )
            .len(),
            1
        );
        // Ruby
        assert_eq!(
            ruby_findings(
                complex_condition,
                "def check(a, b, c, d, e)\n  a && b && !(c && d && e)\nend\n",
                &Options::default()
            )
            .len(),
            1
        );
        // F# applies the function `not`, so the negated group is an application, not a prefix node.
        assert_eq!(
            fsharp_findings(
                complex_condition,
                "let check a b c d e =\n    a && b && not (c && d && e)\n",
                &Options::default()
            )
            .len(),
            1
        );
    }

    type LanguageFindings = fn(fn(&Document) -> Vec<Violation>, &str, &Options) -> Vec<Reported>;

    #[test]
    fn every_language_sees_through_a_comment_inside_parentheses() {
        // The baseline `(a OP b) OP (c OP d)` is one mixed finding of four weight. A comment is
        // not part of the condition, so the commented version must report exactly the same
        // finding: same count, same weight, same place.
        let cases: Vec<(&str, LanguageFindings, &str, &str)> = vec![
            // Python
            (
                "Python",
                python_findings,
                "def check(a, b, c, d):\n    return (a and b) or (c and d)\n",
                "def check(a, b, c, d):\n    return (a and b # why\n            ) or (c and d)\n",
            ),
            // JavaScript
            (
                "JavaScript",
                javascript_findings,
                "function check(a, b, c, d) {\n    return (a && b) || (c && d);\n}\n",
                "function check(a, b, c, d) {\n    return (a && b // why\n        ) || (c && d);\n}\n",
            ),
            // TypeScript
            (
                "TypeScript",
                typescript_findings,
                "function check(a: boolean, b: boolean, c: boolean, d: boolean): boolean {\n    return (a && b) || (c && d);\n}\n",
                "function check(a: boolean, b: boolean, c: boolean, d: boolean): boolean {\n    return (a && b // why\n        ) || (c && d);\n}\n",
            ),
            // Kotlin
            (
                "Kotlin",
                kotlin_findings,
                "fun check(a: Boolean, b: Boolean, c: Boolean, d: Boolean): Boolean {\n    return (a && b) || (c && d)\n}\n",
                "fun check(a: Boolean, b: Boolean, c: Boolean, d: Boolean): Boolean {\n    return (a && b // why\n        ) || (c && d)\n}\n",
            ),
            // C#
            (
                "C#",
                csharp_findings,
                "bool Check(bool a, bool b, bool c, bool d) {\n    return (a && b) || (c && d);\n}\n",
                "bool Check(bool a, bool b, bool c, bool d) {\n    return (a && b // why\n        ) || (c && d);\n}\n",
            ),
            // C++
            (
                "C++",
                cpp_findings,
                "bool check(bool a, bool b, bool c, bool d) {\n    return (a && b) || (c && d);\n}\n",
                "bool check(bool a, bool b, bool c, bool d) {\n    return (a && b // why\n        ) || (c && d);\n}\n",
            ),
            // Erlang counts `andalso` / `orelse`; its comment runs to the end of the line.
            (
                "Erlang",
                erlang_findings,
                "-module(check).\n-export([check/4]).\ncheck(A, B, C, D) ->\n    (A andalso B) orelse (C andalso D).\n",
                "-module(check).\n-export([check/4]).\ncheck(A, B, C, D) ->\n    (A andalso B % why\n    ) orelse (C andalso D).\n",
            ),
            // Rust
            (
                "Rust",
                rust_findings,
                "fn check(a: bool, b: bool, c: bool, d: bool) -> bool {\n    (a && b) || (c && d)\n}\n",
                "fn check(a: bool, b: bool, c: bool, d: bool) -> bool {\n    (a && b // why\n    ) || (c && d)\n}\n",
            ),
            // Ruby
            (
                "Ruby",
                ruby_findings,
                "def check(a, b, c, d)\n  (a && b) || (c && d)\nend\n",
                "def check(a, b, c, d)\n  (a && b # why\n  ) || (c && d)\nend\n",
            ),
            // F#
            (
                "F#",
                fsharp_findings,
                "let check a b c d =\n    (a && b) || (c && d)\n",
                "let check a b c d =\n    (a && b // why\n    ) || (c && d)\n",
            ),
        ];
        let mut changed: Vec<&str> = Vec::new();
        for (language, detect, without, with) in cases {
            let baseline = detect(complex_condition, without, &Options::default());
            assert_eq!(
                baseline.len(),
                1,
                "{language}: the baseline without the comment reports one finding"
            );
            let commented = detect(complex_condition, with, &Options::default());
            if commented != baseline {
                changed.push(language);
            }
        }
        assert!(
            changed.is_empty(),
            "a comment inside parentheses changed the result: {changed:?}"
        );
    }

    const PY: &str = "def check(a, b, c, d, e):\n    return a and b and c and d and e\n";
    const JS: &str = "function check(a, b, c, d, e) {\n    return a && b && c && d && e;\n}\n";
    const TS: &str = "function check(a: boolean, b: boolean, c: boolean, d: boolean, e: boolean): boolean {\n    return a && b && c && d && e;\n}\n";
    const KT: &str = "fun check(a: Boolean, b: Boolean, c: Boolean, d: Boolean, e: Boolean): Boolean {\n    return a && b && c && d && e\n}\n";
    const CS: &str = "bool Check(bool a, bool b, bool c, bool d, bool e) {\n    return a && b && c && d && e;\n}\n";
    const CPP: &str = "bool check(bool a, bool b, bool c, bool d, bool e) {\n    return a && b && c && d && e;\n}\n";
    const ERLANG: &str = "-module(check).\n-export([check/5]).\ncheck(A, B, C, D, E) ->\n    A andalso B andalso C andalso D andalso E.\n";
    const RUST: &str = "fn check(a: bool, b: bool, c: bool, d: bool, e: bool) -> bool {\n    a && b && c && d && e\n}\n";
    const RUBY: &str = "def check(a, b, c, d, e)\n  a && b && c && d && e\nend\n";
    const FSHARP: &str = "let check a b c d e =\n    a && b && c && d && e\n";
}
