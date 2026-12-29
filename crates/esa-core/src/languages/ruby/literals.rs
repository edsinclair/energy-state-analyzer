//! # Ruby literals
//!
//! Ruby's strings, symbols, constants, and the comparisons made with them.

use esa_grammars::{Node, NodeKind, ParsedSource};

use super::super::comparison_syntax::{ComparisonOperators, binary_comparisons};
use super::super::{EqualityComparison, MembershipComparison};
use crate::traversal::{code_children, named_children};

pub const STRING: &str = "string";
const SYMBOL: &str = "simple_symbol";
/// One string of a `%w[]` list.
pub const WORD: &str = "bare_string";
const EQUALITY: ComparisonOperators = ComparisonOperators {
    equal: &["=="],
    not_equal: &["!="],
};

pub fn equality_comparisons<'tree>(
    node: Node<'tree>,
    parsed: &ParsedSource,
) -> Vec<EqualityComparison<'tree>> {
    binary_comparisons(&EQUALITY, "binary", node, parsed)
}

/// `%w[a b].include?(x)` and `["a", "b"].include?(x)`: a variable tested against strings.
pub fn membership_comparisons<'tree>(
    node: Node<'tree>,
    parsed: &ParsedSource,
) -> Vec<MembershipComparison<'tree>> {
    let is_include = node.kind_name() == "call"
        && node
            .child_by_field_name("method")
            .is_some_and(|method| parsed.text_of(method) == "include?");
    if !is_include {
        return Vec::new();
    }
    let collection = node
        .child_by_field_name("receiver")
        .filter(|receiver| matches!(receiver.kind_name(), "array" | "string_array"));
    let tested = node
        .child_by_field_name("arguments")
        .map(code_children)
        .and_then(|arguments| match arguments.as_slice() {
            [only] => Some(*only),
            _ => None,
        });
    let (Some(collection), Some(left)) = (collection, tested) else {
        return Vec::new();
    };
    let values = code_children(collection);
    let all_strings = values
        .iter()
        .all(|value| matches!(value.kind_name(), STRING | WORD));
    if values.is_empty() || !all_strings {
        return Vec::new();
    }
    let values = values
        .into_iter()
        .map(|value| {
            named_children(value)
                .first()
                .map_or_else(String::new, |content| parsed.text_of(*content))
        })
        .collect();
    vec![MembershipComparison { left, values }]
}

/// Whether a keyword argument or a hash key names this number, alone or as one of its list.
///
/// decision: `precision: 10` and `widths: [40, 60]` say what their numbers are, as `active: true`
/// says what its boolean is. A number under a number key, or inside a calculation, is unnamed.
pub fn is_labelled_value(node: Node, _parsed: &ParsedSource) -> bool {
    let mut value = node;
    for wrapper in ["unary", "array"] {
        if let Some(parent) = value
            .parent()
            .filter(|parent| parent.kind_name() == wrapper)
        {
            value = parent;
        }
    }
    value.parent().is_some_and(|pair| {
        pair.kind_name() == "pair"
            && pair.child_by_field_name("value") == Some(value)
            && pair
                .child_by_field_name("key")
                .is_some_and(|key| matches!(key.kind_name(), "hash_key_symbol" | SYMBOL | STRING))
    })
}

/// Whether a node assigns a constant, which names every literal inside it.
///
/// decision: wherever it is written, as a constant in a class body is as much a name as one at the
/// top of a file.
pub fn is_explicit_constant(node: Node, _parsed: &ParsedSource) -> bool {
    node.kind_name() == "assignment"
        && node
            .child_by_field_name("left")
            .is_some_and(|left| matches!(left.kind_name(), "constant" | "scope_resolution"))
}

/// The default of an optional or a keyword parameter, which the parameter names.
pub fn is_default_parameter_value(node: Node) -> bool {
    node.parent().is_some_and(|parent| {
        matches!(
            parent.kind_name(),
            "optional_parameter" | "keyword_parameter"
        ) && parent
            .child_by_field_name("value")
            .is_some_and(|value| value.id() == node.id())
    })
}

pub fn is_interpolated_string(node: Node, _parsed: &ParsedSource) -> bool {
    named_children(node)
        .iter()
        .any(|part| part.kind_name() == "interpolation")
}

/// A literal that a `when` or `==` can select by: a plain string, a number, or a symbol.
pub fn is_case_literal(node: Node, parsed: &ParsedSource) -> bool {
    match node.kind_name() {
        STRING => !is_interpolated_string(node, parsed),
        "integer" | "float" | SYMBOL => true,
        _ => false,
    }
}

#[cfg(all(test, feature = "ruby"))]
mod tests {
    use crate::detectors::magic_number::magic_number;
    use crate::detectors::magic_string::magic_string;
    use crate::detectors::opaque_boolean::opaque_boolean;
    use crate::detectors::test_support::ruby_findings;
    use crate::options::Options;

    #[test]
    fn symbols_and_labelled_booleans_are_not_literals_to_name() {
        let source = "save(user, validate: false)\nif state == :paid\n  go\nend\n";
        assert!(ruby_findings(opaque_boolean, source, &Options::default()).is_empty());
        assert!(ruby_findings(magic_string, source, &Options::default()).is_empty());
    }

    #[test]
    fn a_word_of_a_list_is_a_string() {
        let source = "%w[void].include?(a)\n[\"void\"].include?(a)\n";
        assert_eq!(
            ruby_findings(magic_string, source, &Options::default()).len(),
            1
        );
    }

    #[test]
    fn a_number_with_a_label_is_not_magic() {
        let labelled = "column(:a, precision: 10, scale: -4, widths: [40, 60], at: { x: 7 })\n";
        assert!(ruby_findings(magic_number, labelled, &Options::default()).is_empty());
        let unlabelled = "round(a, 10)\nwidths([40, 60])\nb({ 5 => c })\nd(e: f * 9)\n";
        assert_eq!(
            ruby_findings(magic_number, unlabelled, &Options::default()).len(),
            5
        );
    }
}
