//! # Ruby adapter
//!
//! How Ruby's syntax is read by the detectors, from `tree-sitter-ruby`.
//!
//! decision: Ruby states no types, so the rules that need a stated type report nothing.

mod control_flow;
mod idioms;
mod literals;
mod structure;

use esa_grammars::{Grammar, Node, NodeKind, ParsedSource};

use super::cognitive_syntax::BooleanSyntax;
use super::dispatch_syntax::ArmSyntax;
use super::structure::GenericBrackets;
use super::{BooleanOperator, CasePatternSyntax, FunctionHead, LanguageAdapter, NodeKinds};
use crate::test_file::is_test_file;
use literals::{
    STRING, WORD, equality_comparisons, is_case_literal, is_default_parameter_value,
    is_explicit_constant, is_interpolated_string, membership_comparisons,
};

const ASSIGNMENT: &str = "assignment";

const BOOLEANS: BooleanSyntax = BooleanSyntax {
    expression: "binary",
    and: &["&&", "and"],
    or: &["||", "or"],
};

const CALL_ARGUMENTS: super::call_syntax::ArgumentList = super::call_syntax::ArgumentList {
    list: structure::ARGUMENT_LIST,
    call: structure::CALL,
};

fn boolean_operator(node: Node, _parsed: &ParsedSource) -> Option<BooleanOperator> {
    BOOLEANS.operator_of(node)
}

/// The blocks that add no level in a file laid out with blocks.
///
/// decision: a spec's `describe`, `context`, and `it` and a route file's `namespace` and
/// `resources` are layout. Conditionals and loops inside them still count.
fn flat_nesting_kinds(file_name: &str) -> &'static [&'static str] {
    if is_test_file(file_name) || is_route_file(file_name) {
        &[control_flow::BRACE_BLOCK, control_flow::DO_BLOCK]
    } else {
        &[]
    }
}

/// Whether a path is one Rails reads routes from: `config/routes.rb` or below `config/routes/`.
fn is_route_file(path: &str) -> bool {
    let segments: Vec<&str> = path.split(['/', '\\']).collect();
    segments.ends_with(&["config", "routes.rb"])
        || segments.windows(2).any(|pair| pair == ["config", "routes"])
}

pub static ADAPTER: LanguageAdapter = LanguageAdapter {
    grammar: Grammar::Ruby,
    import_info: structure::import_info,
    is_import: structure::is_import,
    is_re_export: |_, _, _| false,
    is_type_only_import: |_| false,
    is_standard_library_import: structure::is_standard_library_import,
    return_kinds: &["return"],
    tail_value_kinds: &[],
    else_keyword: None,
    boolean_type_names: &[],
    negation_prefixes: &["not", "!"],
    built_in_value_types: &[],
    parameter_grouping: "Group related parameters into a value object, or split the method.",
    null_literals: &["nil"],
    null_equality_operators: &["=="],
    import_brings_members_into_scope: false,
    member_import_fan_out_bar: None,
    module_scope_kinds: &[],
    is_class_definition: structure::is_class_definition,
    class_name: structure::class_name,
    base_class_names: structure::base_class_names,
    separate_declarations: |_, _| Vec::new(),
    is_static_method: structure::is_static_method,
    generic_brackets: GenericBrackets {
        open: "[",
        close: "]",
    },
    is_inline_test_code: |_, _| false,
    is_test_scope: |_, _| false,
    implements_contract: |_| false,
    is_signature: |_| false,
    kinds: NodeKinds {
        number_literals: &["integer", "float"],
        assignment: Some(ASSIGNMENT),
        expression_statement: None,
        module: Some("program"),
        export_statement: None,
        string_literals: &[STRING, WORD],
        block: Some("body_statement"),
        branch_blocks: &["then", "else", "do", "block_body"],
        if_statement: Some(control_flow::IF),
        unless_statement: Some(control_flow::UNLESS),
        else_clause: Some(control_flow::ELSE),
        import_statement: None,
        import_from_statement: None,
        additional_import_kinds: &[structure::CALL],
    },
    subscript_kinds: &["element_reference"],
    type_annotations: super::NO_TYPE_ANNOTATIONS,
    numeric_literal_text: |node, parsed| parsed.text_of(node),
    is_structural_number: literals::is_labelled_value,
    is_explicit_constant,
    // decision: the last statement of a body is left out, as Ruby returns its value.
    statement_bodies: &[
        "program",
        "body_statement",
        "block_body",
        "then",
        "else",
        "do",
        "ensure",
        "begin",
    ],
    is_default_parameter_value,
    // decision: every block nests, not only one that loops.
    nested_conditional: idioms::nested_conditional,
    type_dispatch: idioms::type_dispatch,
    flat_nesting_kinds,
    nesting_control_kinds: &[
        control_flow::IF,
        control_flow::UNLESS,
        control_flow::WHILE,
        control_flow::UNTIL,
        control_flow::FOR,
        control_flow::CASE,
        control_flow::CASE_MATCH,
        "begin",
        control_flow::IF_MODIFIER,
        control_flow::UNLESS_MODIFIER,
        control_flow::WHILE_MODIFIER,
        control_flow::UNTIL_MODIFIER,
        control_flow::BRACE_BLOCK,
        control_flow::DO_BLOCK,
    ],
    is_else_if: |_| false,
    decision_kinds: &[
        control_flow::IF,
        control_flow::UNLESS,
        control_flow::ELSIF,
        control_flow::WHILE,
        control_flow::UNTIL,
        control_flow::FOR,
        control_flow::CASE,
        control_flow::CASE_MATCH,
        control_flow::RESCUE,
        control_flow::CONDITIONAL,
        control_flow::IF_MODIFIER,
        control_flow::UNLESS_MODIFIER,
        control_flow::WHILE_MODIFIER,
        control_flow::UNTIL_MODIFIER,
        control_flow::RESCUE_MODIFIER,
    ],
    callable_views: structure::callable_views,
    is_function_definition: structure::is_function_definition,
    boolean_operator,
    is_guard_exit: control_flow::is_guard_exit,
    is_try_else_clause: |_| false,
    dispatch: control_flow::dispatch,
    arm_syntax: ArmSyntax {
        wrappers: &[
            "then",
            "block_body",
            "body_statement",
            "parenthesized_statements",
        ],
        terminators: &[],
        steps: &[],
        chains: &[],
    },
    is_trailing_block: |_| false,
    cognitive_structure: control_flow::cognitive_structure,
    is_formatted_or_interpolated_string: is_interpolated_string,
    equality_comparisons,
    membership_comparisons,
    case_patterns: CasePatternSyntax {
        wrappers: &[
            "pattern",
            "alternative_pattern",
            "array_pattern",
            "hash_pattern",
            "keyword_pattern",
            "as_pattern",
        ],
        is_pattern_slot: |parent, child, _| match parent.kind_name() {
            "when" => child.kind_name() == "pattern",
            "in_clause" => parent.child_by_field_name("pattern") == Some(child),
            _ => false,
        },
    },
    key_lookups: None,
    else_if_branches: control_flow::else_if_branches,
    primitive_type_names: &[],
    value_type: |stated| stated,
    callback_parameter_types: |_| None,
    distinct_type_advice: "a value object",
    keyword_only_boundary_kinds: &[],
    branch_condition: control_flow::branch_condition,
    match_string_cases: |_| None,
    error_handling_region: control_flow::error_handling_region,
    loop_kinds: &[
        control_flow::WHILE,
        control_flow::UNTIL,
        control_flow::FOR,
        control_flow::WHILE_MODIFIER,
        control_flow::UNTIL_MODIFIER,
    ],
    function_heads: |node| {
        vec![FunctionHead {
            parameters_root: node,
            parameters: node.child_by_field_name("parameters"),
            body: node,
        }]
    },
    guarded_validation: |_, _| None,
    typed_parameter: |_, _| None,
    return_type: |_, _| None,
    variable_reference_kinds: &["identifier", "instance_variable", structure::CALL],
    is_match_case_literal: is_case_literal,
    is_boolean_literal: |node, _| matches!(node.kind_name(), "true" | "false"),
    // A keyword argument wraps its value in a `pair`, so a labelled boolean is not positional.
    is_positional_call_argument: |node| CALL_ARGUMENTS.holds(node),
    is_sole_call_argument: |node| CALL_ARGUMENTS.is_sole(node),
    boolean_label_advice: "Name it at the call site with a keyword argument",
    validated_type_advice: "returning a value object made only by a parsing method",
    constant_advice: "a frozen UPPER_CASE constant",
    guard_clauses_advice: "guard clauses",
    guard_clause_advice: "a guard clause",
    closed_set_advice: "a frozen constant set of symbols",
    branch_chain_name: "if/elsif",
    // decision: not `case` alone. On a type code that only moves the smell (Ruby Science, "Case
    // Statement").
    dispatch_advice: "a lookup table, or polymorphism when the value is a type code",
    call_site: structure::call_site,
    result_passthrough_kinds: &["parenthesized_statements"],
    piped_into: |_, _| None,
    result_says_nothing: |name| {
        name == "super" || name.ends_with(".new") || super::call_syntax::ends_in_type_name(name)
    },
    own_receiver_prefixes: &["self."],
    calls_own_methods_by_plain_name: true,
    types_written_by: None,
    separate_method_name: None,
    open_import_replaces_definitions: false,
    leaves_parameters_unwritten: |_| false,
    // invariant: not `=`, which also stands before the body of an endless method.
    // tradeoff: a keyword parameter is the same kind with and without a default value.
    varying_parameter_kinds: &[
        "optional_parameter",
        "keyword_parameter",
        "splat_parameter",
        "hash_splat_parameter",
        "forward_parameter",
    ],
    // `&block` is not among the parameters, so it is not counted among the arguments either.
    uncounted_argument_kinds: &[
        "splat_argument",
        "hash_splat_argument",
        "forward_argument",
        "block_argument",
    ],
    names_by_arity: false,
    dictated_methods: &[
        "initialize",
        "method_missing",
        "respond_to_missing?",
        "to_s",
        "inspect",
        "each",
        "<=>",
        "==",
        "hash",
        "eql?",
    ],
    dictated_functions: &[],
    is_constructor_name: |name| name == "new",
};

#[cfg(all(test, feature = "ruby"))]
mod tests {
    use crate::analyze::Document;
    use crate::detectors::cyclomatic::cyclomatic;
    use crate::detectors::nesting::nesting;
    use crate::detectors::parameter_count::parameter_count;
    use crate::detectors::test_support::{Reported, findings_in};
    use crate::options::Options;
    use crate::violation::Violation;
    use esa_grammars::Grammar;

    /// The path a probe stands at, which decides whether it is read as a test.
    struct At(&'static str);

    fn found(detector: fn(&Document) -> Vec<Violation>, at: At, source: &str) -> Vec<Reported> {
        findings_in(Grammar::Ruby, at.0, detector, source, &Options::default())
    }

    const FOUR_BLOCKS: &str = "describe A do\n  context 'b' do\n    context 'c' do\n      it 'd' do\n        run { 1 }\n      end\n    end\n  end\nend\n";

    #[test]
    fn every_block_nests_outside_a_test_file() {
        assert_eq!(found(nesting, At("app/a.rb"), FOUR_BLOCKS).len(), 1);
    }

    #[test]
    fn blocks_do_not_nest_in_a_spec_file() {
        for file_name in ["spec/a.rb", "a_spec.rb", "test/a.rb"] {
            assert!(
                found(nesting, At(file_name), FOUR_BLOCKS).is_empty(),
                "{file_name}"
            );
        }
    }

    #[test]
    fn blocks_do_not_nest_in_a_route_file_but_conditionals_do() {
        for file_name in ["config/routes.rb", "app/config/routes/admin.rb"] {
            assert!(
                found(nesting, At(file_name), FOUR_BLOCKS).is_empty(),
                "{file_name}"
            );
            let conditionals =
                "if a\n if b\n  if c\n   if d\n    if e\n    end\n   end\n  end\n end\nend\n";
            assert_eq!(found(nesting, At(file_name), conditionals).len(), 1);
        }
        assert_eq!(found(nesting, At("app/routes.rb"), FOUR_BLOCKS).len(), 1);
    }

    #[test]
    fn a_keyword_token_is_not_counted_beside_its_construct() {
        let source = "if a\n  if b\n    while c\n      case d\n      when 1 then e\n      end\n    end\n  end\nend\n";
        assert!(found(nesting, At("a.rb"), source).is_empty());
    }

    #[test]
    fn each_keyword_argument_is_a_parameter_and_a_block_is_not() {
        let six = "def a(b, c = 1, *d, e:, f: 2, **g, &h)\nend\n";
        let five = "def a(b, c, d, e:, f:, &g)\nend\n";
        assert_eq!(found(parameter_count, At("a.rb"), six).len(), 1);
        assert!(found(parameter_count, At("a.rb"), five).is_empty());
    }

    #[test]
    fn a_straight_method_has_no_decisions() {
        assert!(found(cyclomatic, At("a.rb"), "def a\n  b\nend\n").is_empty());
    }
}
