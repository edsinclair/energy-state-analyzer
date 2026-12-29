//! # Idioms
//!
//! The findings a language adapter reads from its own idioms: a conditional the language has a
//! flatter way to write, and branching on a type.

use esa_grammars::Node;

use crate::analyze::Document;
use crate::traversal::{Step, walk};
use crate::violation::{Rule, Severity, Violation};

/// One finding of `rule` for each node `judge` speaks of, in source order.
fn findings(
    document: &Document,
    rule: Rule,
    judge: impl Fn(Node, &[Node]) -> Option<(Severity, String)>,
) -> Vec<Violation> {
    let mut found = Vec::new();
    let mut steps = walk(document.parsed.tree().root_node());
    while let Some(step) = steps.next() {
        let Step::Enter(node) = step else { continue };
        if let Some((severity, message)) = judge(node, steps.ancestors()) {
            let start = document.parsed.start_of(node);
            found.push(Violation::new(rule, severity, start, message));
        }
    }
    found
}

/// Report the conditionals the adapter would take out of where they stand.
pub fn nested_conditional(document: &Document) -> Vec<Violation> {
    findings(document, Rule::NestedConditional, |node, ancestors| {
        (document.language.nested_conditional)(node, ancestors, document.parsed)
    })
}

/// Report the branches the adapter reads as chosen by type.
pub fn type_dispatch(document: &Document) -> Vec<Violation> {
    findings(document, Rule::TypeDispatch, |node, _| {
        (document.language.type_dispatch)(node, document.parsed)
            .map(|message| (Severity::Low, message))
    })
}
