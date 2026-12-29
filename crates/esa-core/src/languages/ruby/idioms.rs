//! # Ruby idioms
//!
//! Conditionals that Ruby has a flatter way to write, and branching on a type.

use esa_grammars::{Node, NodeKind, ParsedSource};

use super::control_flow::{
    CASE, CASE_MATCH, CONDITIONAL, ELSIF, IF, IF_MODIFIER, LAMBDA, UNLESS, UNLESS_MODIFIER,
};
use super::structure::{CALL, CLASS, METHOD, MODULE, SINGLETON_METHOD};
use crate::traversal::{code_children, find_descendant, is_one_of};
use crate::violation::Severity;

const CONDITIONALS: [&str; 7] = [
    IF,
    UNLESS,
    IF_MODIFIER,
    UNLESS_MODIFIER,
    CASE,
    CASE_MATCH,
    CONDITIONAL,
];
/// Where the conditionals around a node stop counting: blocks and loops are not among them.
const BOUNDARIES: [&str; 5] = [METHOD, SINGLETON_METHOD, LAMBDA, CLASS, MODULE];
/// Methods that visit a collection, where an `if` that only skips items is a filter.
const VISITORS: [&str; 9] = [
    "each",
    "each_with_index",
    "each_with_object",
    "each_entry",
    "reverse_each",
    "each_key",
    "each_value",
    "each_pair",
    BATCHED,
];
/// Methods that build a list from what the block returns.
const MAPPERS: [&str; 4] = ["map", "collect", "flat_map", "collect_concat"];
/// The visitor that reads a table in batches, where a filter in Ruby would load it whole.
const BATCHED: &str = "find_each";
const ASSIGNMENT: &str = "assignment";
const TYPE_TESTS: [&str; 3] = ["is_a?", "kind_of?", "instance_of?"];
const TYPE_CODES: [&str; 3] = ["class", "type", "kind"];
/// Ruby's own value classes. A method can be given to one only by reopening it, so a branch on
/// them has no better form.
const CORE_CLASSES: [&str; 21] = [
    "Array",
    "BigDecimal",
    "Complex",
    "Date",
    "DateTime",
    "Enumerable",
    "FalseClass",
    "Float",
    "Hash",
    "Integer",
    "NilClass",
    "Numeric",
    "Proc",
    "Range",
    "Rational",
    "Regexp",
    "Set",
    "String",
    "Symbol",
    "Time",
    "TrueClass",
];

fn field_text(node: Node, field: &str, parsed: &ParsedSource) -> Option<String> {
    node.child_by_field_name(field)
        .map(|part| parsed.text_of(part))
}

fn is_field(node: Node, field: &str, part: Node) -> bool {
    node.child_by_field_name(field) == Some(part)
}

fn keyword(node: Node) -> &'static str {
    match node.kind_name() {
        UNLESS | UNLESS_MODIFIER => "unless",
        CASE | CASE_MATCH => "case",
        CONDITIONAL => "ternary",
        _ => "if",
    }
}

/// How many conditionals hold a node in one of their branches, within its method.
///
/// decision: an `elsif` is the same level as its `if`, and a condition or a `case` subject is not
/// inside the conditional it decides.
fn levels_above(node: Node, ancestors: &[Node]) -> usize {
    let mut below = node;
    let mut levels = 0;
    for above in ancestors.iter().rev() {
        if is_one_of(*above, &BOUNDARIES) {
            break;
        }
        let decides = is_field(*above, "condition", below) || is_field(*above, "value", below);
        if is_one_of(*above, &CONDITIONALS) && !decides {
            levels += 1;
        }
        below = *above;
    }
    levels
}

/// The method iterating over the block whose direct statement is under `ancestors`, when it
/// visits or maps a collection.
fn iterator_of(ancestors: &[Node], parsed: &ParsedSource) -> Option<String> {
    let [.., call, block, _body] = ancestors else {
        return None;
    };
    if call.kind_name() != CALL || !is_field(*call, "block", *block) {
        return None;
    }
    field_text(*call, "method", parsed)
        .filter(|method| VISITORS.contains(&method.as_str()) || MAPPERS.contains(&method.as_str()))
}

/// A match assigned in a condition is used in the branch, which a filter cannot pass on.
fn assigns(condition: Node) -> bool {
    condition.kind_name() == ASSIGNMENT
        || find_descendant(condition, |part| part.kind_name() == ASSIGNMENT).is_some()
}

/// Whether a conditional only chooses which items its block works on: the whole body with no
/// `else`, or a leading `next`.
///
/// decision: after other work, a filter would skip that work too.
fn only_skips(node: Node, body: Node) -> bool {
    let statements = code_children(body);
    if statements.first() != Some(&node) {
        return false;
    }
    if statements.len() == 1 {
        return node.child_by_field_name("alternative").is_none();
    }
    matches!(node.kind_name(), IF_MODIFIER | UNLESS_MODIFIER)
        && node
            .child_by_field_name("body")
            .is_some_and(|part| part.kind_name() == "next" && part.named_child_count() == 0)
}

fn filtering_advice(node: Node, ancestors: &[Node], parsed: &ParsedSource) -> Option<String> {
    let method = iterator_of(ancestors, parsed)?;
    let condition = node.child_by_field_name("condition")?;
    if assigns(condition) || !only_skips(node, *ancestors.last()?) {
        return None;
    }
    let advice = if method == BATCHED {
        "Consider moving the condition into the query."
    } else if MAPPERS.contains(&method.as_str()) {
        "Consider `filter_map`, which also drops false and nil results."
    } else {
        "Consider `select` or `reject` before the loop."
    };
    Some(format!(
        "Filtering inside `{method}`: the `{}` only skips items. {advice}",
        keyword(node)
    ))
}

/// A conditional inside another, or one that filters inside an iteration.
///
/// decision: only the second level is reported, so one deep nest is not reported once per level.
pub fn nested_conditional(
    node: Node,
    ancestors: &[Node],
    parsed: &ParsedSource,
) -> Option<(Severity, String)> {
    if !is_one_of(node, &CONDITIONALS) {
        return None;
    }
    if levels_above(node, ancestors) == 1 {
        let message = format!(
            "Nested conditional: this `{}` is inside another conditional. Consider a guard \
             clause, or a method of its own for the inner decision.",
            keyword(node)
        );
        return Some((Severity::Medium, message));
    }
    filtering_advice(node, ancestors, parsed).map(|message| (Severity::Low, message))
}

/// Whether a pattern names a class, as `Integer` does and `LIMIT` does not.
fn names_a_class(value: Node, parsed: &ParsedSource) -> bool {
    matches!(value.kind_name(), "constant" | "scope_resolution") && {
        let path = parsed.text_of(value);
        let last = path.rsplit("::").next().unwrap_or_default();
        last.chars().any(char::is_lowercase)
    }
}

/// The receiver of `x.class`, `x.type`, or `x.kind`, and of `x.class.name`.
fn type_code_receiver(node: Node, parsed: &ParsedSource) -> Option<String> {
    if node.kind_name() != CALL || node.child_by_field_name("arguments").is_some() {
        return None;
    }
    let receiver = node.child_by_field_name("receiver")?;
    let method = field_text(node, "method", parsed)?;
    if method == "name" {
        return type_code_receiver(receiver, parsed);
    }
    TYPE_CODES
        .contains(&method.as_str())
        .then(|| parsed.text_of(receiver))
}

fn is_core_class(value: Node, parsed: &ParsedSource) -> bool {
    let path = parsed.text_of(value);
    CORE_CLASSES.contains(&path.trim_start_matches("::"))
}

/// One question a condition asks about a type: of what, and whether against a core class.
struct TypeTest {
    receiver: String,
    of_core_class: bool,
}

/// What a condition asks the type of: `x.is_a?(A)` or `x.kind == :a`.
fn type_tested(condition: Node, parsed: &ParsedSource) -> Option<TypeTest> {
    let (receiver, against) = match condition.kind_name() {
        CALL => {
            let method = field_text(condition, "method", parsed)?;
            if !TYPE_TESTS.contains(&method.as_str()) {
                return None;
            }
            let arguments = condition.child_by_field_name("arguments")?;
            (
                field_text(condition, "receiver", parsed)?,
                arguments.named_child(0),
            )
        }
        "binary" if field_text(condition, "operator", parsed).as_deref() == Some("==") => (
            type_code_receiver(condition.child_by_field_name("left")?, parsed)?,
            condition.child_by_field_name("right"),
        ),
        _ => return None,
    };
    Some(TypeTest {
        receiver,
        of_core_class: against.is_some_and(|value| is_core_class(value, parsed)),
    })
}

/// Whether two branches of an `if`/`elsif` chain ask the type of the same thing, and not only
/// which core class it is.
fn is_type_chain(node: Node, parsed: &ParsedSource) -> bool {
    let mut tests: Vec<TypeTest> = Vec::new();
    let mut branch = Some(node);
    while let Some(part) = branch.filter(|part| is_one_of(*part, &[IF, ELSIF])) {
        tests.extend(
            part.child_by_field_name("condition")
                .and_then(|condition| type_tested(condition, parsed)),
        );
        branch = part.child_by_field_name("alternative");
    }
    tests.iter().enumerate().any(|(index, test)| {
        tests[..index].iter().any(|earlier| {
            earlier.receiver == test.receiver && !(earlier.of_core_class && test.of_core_class)
        })
    })
}

/// The classes a `case` names in its `when` patterns.
fn classes_named<'tree>(node: Node<'tree>, parsed: &ParsedSource) -> Vec<Node<'tree>> {
    code_children(node)
        .into_iter()
        .filter(|arm| arm.kind_name() == "when")
        .flat_map(code_children)
        .filter(|part| part.kind_name() == "pattern")
        .filter_map(|pattern| pattern.named_child(0))
        .filter(|value| names_a_class(*value, parsed))
        .collect()
}

/// decision: a `case` whose classes are all core ones is left alone, and one that mixes them with
/// others is not. With no class named, the subject has to be a type code.
fn is_type_case(node: Node, parsed: &ParsedSource) -> bool {
    let classes = classes_named(node, parsed);
    if classes.is_empty() {
        return node
            .child_by_field_name("value")
            .is_some_and(|value| type_code_receiver(value, parsed).is_some());
    }
    !classes.iter().all(|class| is_core_class(*class, parsed))
}

/// A `case` or an `if` chain that picks a branch by type.
///
/// decision: `case ... in` is left out, as it is mostly used to take a value apart.
pub fn type_dispatch(node: Node, parsed: &ParsedSource) -> Option<String> {
    let construct = match node.kind_name() {
        CASE if node.is_named() && is_type_case(node, parsed) => "case",
        IF if node.is_named() && is_type_chain(node, parsed) => "if chain",
        _ => return None,
    };
    Some(format!(
        "Type dispatch: this `{construct}` branches on a type. Consider giving each type its own \
         method, or a lookup table when the types are not yours."
    ))
}

#[cfg(all(test, feature = "ruby"))]
mod tests {
    use crate::detectors::idioms::{nested_conditional, type_dispatch};
    use crate::detectors::test_support::ruby_findings;
    use crate::options::Options;

    fn nested(source: &str) -> usize {
        ruby_findings(nested_conditional, source, &Options::default()).len()
    }

    fn dispatches(source: &str) -> usize {
        ruby_findings(type_dispatch, source, &Options::default()).len()
    }

    #[test]
    fn a_conditional_inside_another_is_reported_once_per_nest() {
        assert_eq!(nested("if a\n  if b\n    if c\n    end\n  end\nend\n"), 1);
        assert_eq!(nested("if a\n  return 1 if b\nend\n"), 1);
        assert_eq!(nested("case a\nwhen 1\n  b ? c : d\nend\n"), 1);
        assert_eq!(
            nested("unless a\n  items.each { |i| go(i) if i }\nend\n"),
            1
        );
    }

    #[test]
    fn a_single_level_is_not_reported() {
        for source in [
            "if a\n  b\nelsif c\n  d\nelse\n  e\nend\n",
            "if (a ? b : c)\n  d\nend\n",
            "case (a ? b : c)\nwhen 1 then d\nend\n",
            "if a\n  def f\n    g if h\n  end\nend\n",
            "def f\n  return if a\n  b if c\nend\n",
        ] {
            assert_eq!(nested(source), 0, "{source}");
        }
    }

    #[test]
    fn an_if_that_only_filters_an_iteration_is_reported() {
        for source in [
            "a.each { |o| o.save if o.dirty? }\n",
            "a.each do |o|\n  if o.paid?\n    pay(o)\n  end\nend\n",
            "a.each do |o|\n  next unless o.paid?\n  pay(o)\nend\n",
            "a.map { |o| o.total if o.paid? }\n",
            "a.find_each { |o| o.save unless o.done? }\n",
        ] {
            assert_eq!(nested(source), 1, "{source}");
        }
    }

    #[test]
    fn an_if_a_filter_cannot_replace_is_not_reported() {
        for source in [
            "a.each do |o|\n  if o.paid?\n    pay(o)\n  else\n    bill(o)\n  end\nend\n",
            "a.each do |o|\n  log(o)\n  pay(o) if o.paid?\nend\n",
            "a.each do |o|\n  next 0 unless o.paid?\n  pay(o)\nend\n",
            "a.each { |o| use(m) if (m = o.match(x)) }\n",
            "a.transaction { pay if b }\n",
        ] {
            assert_eq!(nested(source), 0, "{source}");
        }
    }

    #[test]
    fn branching_on_a_type_is_reported() {
        for source in [
            "case a\nwhen Order then 1\nend\n",
            "case a\nwhen Hash then 1\nwhen Order then 2\nend\n",
            "if a.is_a?(Hash)\n  1\nelsif a.is_a?(Order)\n  2\nend\n",
            "case a\nwhen Foo, Bar::Baz then 1\nend\n",
            "case a.class\nwhen x then 1\nend\n",
            "case a.class.name\nwhen 'A' then 1\nend\n",
            "case a.kind\nwhen :b then 1\nend\n",
            "if a.is_a?(B)\n  1\nelsif a.kind_of?(C)\n  2\nend\n",
            "if a.type == 'b'\n  1\nelsif a.type == 'c'\n  2\nend\n",
        ] {
            assert_eq!(dispatches(source), 1, "{source}");
        }
    }

    #[test]
    fn telling_core_classes_apart_is_not_reported() {
        for source in [
            "case a\nwhen Hash then 1\nwhen Array, ::String then 2\nwhen nil then 3\nend\n",
            "case a.class\nwhen Integer then 1\nend\n",
            "if a.is_a?(Hash)\n  1\nelsif a.is_a?(Array)\n  2\nend\n",
            "if a.class == Time\n  1\nelsif a.class == Date\n  2\nend\n",
        ] {
            assert_eq!(dispatches(source), 0, "{source}");
        }
    }

    #[test]
    fn a_single_type_test_and_a_case_on_values_are_not() {
        for source in [
            "case a\nwhen LIMIT, Float::INFINITY then 1\nend\n",
            "case a\nin Integer then 1\nend\n",
            "case a.status\nwhen :b then 1\nend\n",
            "if a.is_a?(B)\n  1\nelsif c.is_a?(D)\n  2\nend\n",
            "go if a.is_a?(B) || a.is_a?(C)\n",
        ] {
            assert_eq!(dispatches(source), 0, "{source}");
        }
    }
}
