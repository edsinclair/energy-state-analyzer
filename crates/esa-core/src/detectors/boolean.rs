//! # Boolean expressions
//!
//! One reading of a boolean expression: its operators and operands in source order, with
//! parentheses transparent. Shared by the cognitive-complexity measure and the complex-condition
//! rule, which differ in what they see through — a reading decides whether a negated group is an
//! operand scored on its own or part of the expression it is negated from, and whether a Rust
//! let-chain counts as one expression.

use esa_grammars::{Node, NodeKind};

use crate::analyze::Document;
use crate::languages::{BooleanOperator, CognitiveStructure};
use crate::traversal::{children, named_children, without_comments};

/// One reading of a boolean expression: what the reader counts as part of one expression.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reading {
    /// Cognitive complexity's reading: a negated group is an operand scored on its own, and a
    /// Rust let-chain is left alone until ticket 0014.
    Cognitive,
    /// Complex condition's reading: a negation is part of the condition the reader holds, so
    /// negated groups are transparent, and a let-chain counts as one expression.
    ComplexCondition,
}

/// One part of a boolean expression in source order, with parentheses removed.
pub(crate) enum BooleanPart<'tree> {
    /// An operator, located at its token so a multi-line condition gets accurate heatmap lines.
    Operator(Node<'tree>, BooleanOperator),
    Operand(Node<'tree>),
}

/// The operator token between two operands, or the whole expression when no child lies between.
fn operator_anchor<'tree>(node: Node<'tree>, left: Node, right: Node) -> Node<'tree> {
    children(node)
        .into_iter()
        .find(|child| {
            child.start_byte() >= left.end_byte() && child.end_byte() <= right.start_byte()
        })
        .unwrap_or(node)
}

/// One step of flattening a boolean expression: a node still to read, or a part already read
/// that waits for its place in source order.
enum Pending<'tree> {
    Expand(Node<'tree>),
    Emit(BooleanPart<'tree>),
}

/// The expression a node negates, when it is one: its first child is one of the language's
/// negation prefixes (`!` or `not`) and exactly one named child remains.
///
/// decision: a negation is recognised by spelling and child shape, not by node kind, because the
/// grammars disagree on the kind — a prefix or unary node in nine of them, and in F# the
/// application of the function `not`. `f(not, x)` keeps two named children and stays a call.
pub(crate) fn negated_operand<'tree>(
    document: &Document,
    node: Node<'tree>,
) -> Option<Node<'tree>> {
    let prefixes = document.language.negation_prefixes;
    let code = without_comments(children(node));
    let (operator, rest) = code.split_first()?;
    if !prefixes.contains(&document.parsed.text_of(*operator).as_str()) {
        return None;
    }
    let mut operands = rest.iter().copied().filter(|child| child.is_named());
    let operand = operands.next()?;
    operands.next().is_none().then_some(operand)
}

// Rust joins a let-chain's conditions with `&&`; the joining token is an anonymous child of the
// `let_chain` node, so the boolean splitting reads it by the token's kind.
const LET_CHAIN: &str = "let_chain";

/// Whether a node is Rust's let-chain, the n-ary conjunction a `let` condition opens.
///
/// decision: only the complex-condition rule reads a let-chain as one expression. Cognitive
/// complexity leaves it alone until ticket 0014, so it stays off the shared reading.
pub(crate) fn is_let_chain(node: Node<'_>) -> bool {
    node.kind_name() == LET_CHAIN
}

/// Schedule a let-chain's parts: each named child is an operand to expand and each joining
/// `&&`/`||` token is an operator.
///
/// invariant: scheduled last to first, so the chain is read in source order.
fn schedule_let_chain<'tree>(node: Node<'tree>, pending: &mut Vec<Pending<'tree>>) {
    let mut scheduled: Vec<Pending<'tree>> = Vec::new();
    for child in without_comments(children(node)) {
        if let Some(operator) = let_chain_operator(child) {
            scheduled.push(Pending::Emit(BooleanPart::Operator(child, operator)));
        } else if child.is_named() {
            scheduled.push(Pending::Expand(child));
        }
    }
    pending.extend(scheduled.into_iter().rev());
}

/// The operator a let-chain's joining token applies. A let-chain is Rust's, and Rust joins it
/// with `&&` and `||`.
fn let_chain_operator(node: Node<'_>) -> Option<BooleanOperator> {
    match node.kind_name() {
        "&&" => Some(BooleanOperator::And),
        "||" => Some(BooleanOperator::Or),
        _ => None,
    }
}

/// Read one node of a boolean expression. An operator schedules its operands around itself,
/// parentheses schedule what they hold, and any other node is an operand, which is returned.
/// A complex-condition reading additionally sees through a negation and counts a let-chain.
///
/// invariant: what is scheduled is pushed last to first, so it is read in source order.
fn expand<'tree>(
    document: &Document,
    node: Node<'tree>,
    pending: &mut Vec<Pending<'tree>>,
    reading: Reading,
) -> Option<BooleanPart<'tree>> {
    if reading == Reading::ComplexCondition
        && let Some(operand) = negated_operand(document, node)
    {
        pending.push(Pending::Expand(operand));
        return None;
    }
    if reading == Reading::ComplexCondition && is_let_chain(node) {
        schedule_let_chain(node, pending);
        return None;
    }
    let language = document.language;
    if let Some(operator) = (language.boolean_operator)(node, document.parsed) {
        let operands = named_children(node);
        match (operands.first(), operands.last()) {
            (Some(&left), Some(&right)) if left != right => {
                let anchor = operator_anchor(node, left, right);
                pending.push(Pending::Expand(right));
                pending.push(Pending::Emit(BooleanPart::Operator(anchor, operator)));
                pending.push(Pending::Expand(left));
            }
            _ => pending.extend(
                operands
                    .into_iter()
                    .rev()
                    .map(|operand| Pending::Emit(BooleanPart::Operand(operand))),
            ),
        }
        return None;
    }
    match (language.cognitive_structure)(node, document.parsed) {
        Some(CognitiveStructure::BooleanGroup(inner)) => {
            pending.push(Pending::Expand(inner));
            None
        }
        _ => Some(BooleanPart::Operand(node)),
    }
}

/// Flatten a boolean expression into operators and operands in source order, with the cognitive
/// reading: a negation or any other expression is an operand, so a boolean sequence inside it is
/// scored on its own.
///
/// decision: parentheses around one expression continue the sequence.
/// invariant: an operator with fewer than two distinct named operands contributes no operator
/// part; its named children become operands.
pub(crate) fn cognitive_parts<'tree>(
    document: &Document,
    expression: Node<'tree>,
) -> Vec<BooleanPart<'tree>> {
    flatten(document, expression, Reading::Cognitive)
}

/// Flatten a boolean expression into operators and operands in source order, with the
/// complex-condition reading: negated groups are transparent and let-chains are counted, so the
/// operators of `not (…)` and of a Rust let-chain count toward the expression that holds them.
pub(crate) fn complex_condition_parts<'tree>(
    document: &Document,
    expression: Node<'tree>,
) -> Vec<BooleanPart<'tree>> {
    flatten(document, expression, Reading::ComplexCondition)
}

fn flatten<'tree>(
    document: &Document,
    expression: Node<'tree>,
    reading: Reading,
) -> Vec<BooleanPart<'tree>> {
    let mut parts = Vec::new();
    let mut pending = vec![Pending::Expand(expression)];
    while let Some(next) = pending.pop() {
        let part = match next {
            Pending::Emit(part) => Some(part),
            Pending::Expand(node) => expand(document, node, &mut pending, reading),
        };
        parts.extend(part);
    }
    parts
}
