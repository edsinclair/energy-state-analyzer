//! # Logical control flow
//!
//! Reports a boolean `and`/`or` expression used directly as a statement: its value is discarded,
//! so the operator is there only to run its right side conditionally, which an `if` says openly.

use crate::analyze::Document;
use crate::languages::{BooleanOperator, LanguageAdapter};
use crate::traversal::{Step, code_children, has_kind, is_one_of, walk};
use crate::violation::{Rule, Severity, Violation};
use esa_grammars::Node;

/// How the message spells each operator, whatever the language's own spelling.
fn spelling(operator: BooleanOperator) -> &'static str {
    match operator {
        BooleanOperator::And => "&&",
        BooleanOperator::Or => "||",
    }
}

/// Report every boolean operation whose parent is an expression statement, in source order, at
/// low severity.
///
/// invariant: conditions and value-producing expressions are never reported — only an operation
/// that is itself the whole statement.
/// The clauses a body carries after its statements, which leave the last of them its value.
const TRAILING_CLAUSES: [&str; 3] = ["rescue", "else", "ensure"];

/// Whether a node is a statement whose value nothing reads.
fn drops_value(language: &LanguageAdapter, parent: Node, node: Node) -> bool {
    if has_kind(parent, language.kinds.expression_statement) {
        return true;
    }
    is_one_of(parent, language.statement_bodies)
        && code_children(parent)
            .into_iter()
            .rfind(|part| !is_one_of(*part, &TRAILING_CLAUSES))
            .is_some_and(|last| last != node)
}

pub fn logical_control_flow(document: &Document) -> Vec<Violation> {
    let language = document.language;
    let mut findings = Vec::new();
    let mut steps = walk(document.parsed.tree().root_node());
    while let Some(step) = steps.next() {
        let Step::Enter(node) = step else { continue };
        let dropped = steps
            .ancestors()
            .last()
            .is_some_and(|parent| drops_value(language, *parent, node));
        if !dropped || (language.is_guard_exit)(node, document.parsed) {
            continue;
        }
        if let Some(operator) = (language.boolean_operator)(node, document.parsed) {
            findings.push(Violation::new(
                Rule::LogicalControlFlow,
                Severity::Low,
                document.parsed.start_of(node),
                format!(
                    "If-statement disguised as '{}'. Consider an explicit if-statement instead.",
                    spelling(operator)
                ),
            ));
        }
    }
    findings
}

#[cfg(all_languages)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::detectors::test_support::python_findings;
    use crate::options::Options;

    fn reported(source: &str) -> Vec<(usize, usize, String)> {
        python_findings(logical_control_flow, source, &Options::default())
            .into_iter()
            .map(|finding| (finding.line, finding.column, finding.message))
            .collect()
    }

    #[test]
    fn a_statement_level_and_or_or_is_reported_with_its_operator() {
        let found = reported("def f(a, b):\n    a and b()\n    a or b()\n");

        assert_eq!(
            found,
            [
                (
                    1,
                    4,
                    "If-statement disguised as '&&'. Consider an explicit if-statement instead."
                        .to_owned()
                ),
                (
                    2,
                    4,
                    "If-statement disguised as '||'. Consider an explicit if-statement instead."
                        .to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_chain_is_reported_once_at_the_outermost_operation() {
        assert_eq!(reported("a and b and c()\n").len(), 1);
    }

    #[test]
    fn conditions_and_values_are_not_reported() {
        assert!(
            reported(
                "def f(a, b):\n    x = a and b\n    if a or b:\n        pass\n    return a and b\n"
            )
            .is_empty()
        );
    }

    #[test]
    fn a_parenthesized_operation_is_not_the_statement_itself() {
        assert!(reported("(a and b())\n").is_empty());
    }
}
