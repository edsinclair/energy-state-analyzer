//! # Ruby structure
//!
//! Ruby's methods, lambdas, classes, modules, calls, and `require`s.

use esa_grammars::{Node, NodeKind, ParsedSource};

use super::super::call_syntax::{Argument, CallSite};
use super::super::callable_view::CallableView;
use super::super::structure::{AnonymousBindingScope, CallableRole, ImportInfo, ImportKind};
use super::control_flow::LAMBDA;
use crate::traversal::{child_of_kind, code_children, named_children};

pub const METHOD: &str = "method";
pub const SINGLETON_METHOD: &str = "singleton_method";
pub const CLASS: &str = "class";
pub const MODULE: &str = "module";
pub const CALL: &str = "call";
pub const ARGUMENT_LIST: &str = "argument_list";
/// The one `require` whose path starts at the requiring file.
const REQUIRE_RELATIVE: &str = "require_relative";
const SINGLETON_CLASS: &str = "singleton_class";
const BODY_STATEMENT: &str = "body_statement";

/// The name of a node's field, as written.
fn field_text(node: Node, field: &str, parsed: &ParsedSource) -> Option<String> {
    node.child_by_field_name(field)
        .map(|part| parsed.text_of(part))
}

/// The parameters a caller passes.
///
/// decision: `&block` is left out. Every method takes a block whether or not it names one, so
/// naming it adds nothing a caller has to pass in order.
fn parameters_of<'tree>(node: Node<'tree>) -> Vec<Node<'tree>> {
    node.child_by_field_name("parameters")
        .map(|list| {
            code_children(list)
                .into_iter()
                .filter(|parameter| parameter.kind_name() != "block_parameter")
                .collect()
        })
        .unwrap_or_default()
}

/// The methods and `->` lambdas a node defines.
///
/// decision: a block passed to a call is not a callable of its own; its contents count toward the
/// method or script around it.
pub fn callable_views<'tree>(node: Node<'tree>, parsed: &ParsedSource) -> Vec<CallableView<'tree>> {
    if !node.is_named() {
        return Vec::new();
    }
    let (role, binding_name) = match node.kind_name() {
        METHOD | SINGLETON_METHOD => (
            CallableRole::NamedDefinition,
            field_text(node, "name", parsed),
        ),
        LAMBDA => match node
            .parent()
            .filter(|parent| parent.kind_name() == "assignment")
        {
            Some(assignment) => (
                CallableRole::BoundAnonymous(AnonymousBindingScope::Module),
                field_text(assignment, "left", parsed),
            ),
            None => (CallableRole::InlineAnonymous, None),
        },
        _ => return Vec::new(),
    };
    vec![CallableView {
        anchor: node,
        body: node.child_by_field_name("body").unwrap_or(node),
        return_type_root: node,
        role,
        binding_name,
        parameters: parameters_of(node),
        continues: false,
        more_bodies: Vec::new(),
    }]
}

pub fn is_function_definition(node: Node) -> bool {
    node.is_named() && matches!(node.kind_name(), METHOD | SINGLETON_METHOD)
}

/// A class, or a module that holds methods of its own.
///
/// decision: a module that only namespaces other definitions is not one, or `module A` around
/// `class B` would read as two unrelated classes.
pub fn is_class_definition(node: Node) -> bool {
    if !node.is_named() {
        return false;
    }
    match node.kind_name() {
        CLASS => true,
        MODULE => child_of_kind(node, BODY_STATEMENT).is_some_and(|body| {
            named_children(body)
                .into_iter()
                .any(|part| matches!(part.kind_name(), METHOD | SINGLETON_METHOD))
        }),
        _ => false,
    }
}

pub fn class_name(node: Node, parsed: &ParsedSource) -> Option<String> {
    field_text(node, "name", parsed)
}

pub fn base_class_names(node: Node, parsed: &ParsedSource) -> Vec<String> {
    node.child_by_field_name("superclass")
        .map(|superclass| {
            named_children(superclass)
                .into_iter()
                .map(|base| parsed.text_of(base))
                .collect()
        })
        .unwrap_or_default()
}

/// `def self.name`, or a method inside `class << self`.
pub fn is_static_method(node: Node, _parsed: &ParsedSource) -> bool {
    node.kind_name() == SINGLETON_METHOD
        || node
            .parent()
            .and_then(|body| body.parent())
            .is_some_and(|owner| owner.is_named() && owner.kind_name() == SINGLETON_CLASS)
}

fn arguments_of(call: Node) -> Vec<Node> {
    call.child_by_field_name("arguments")
        .map(code_children)
        .unwrap_or_default()
}

/// An argument, with the name a keyword argument gives it.
fn argument<'tree>(element: Node<'tree>, parsed: &ParsedSource) -> Argument<'tree> {
    let pair = (element.kind_name() == "pair")
        .then(|| {
            element
                .child_by_field_name("key")
                .zip(element.child_by_field_name("value"))
        })
        .flatten();
    match pair {
        Some((key, value)) => Argument {
            label: Some(parsed.text_of(key)),
            value,
        },
        None => Argument::positional(element),
    }
}

/// A call's name, receiver, and arguments.
///
/// decision: the name holds the receiver only when that is a variable or a constant, as
/// `user.name` and `Time.now`; a call on the result of a call is named by its method alone.
pub fn call_site<'tree>(node: Node<'tree>, parsed: &ParsedSource) -> Option<CallSite<'tree>> {
    if node.kind_name() != CALL {
        return None;
    }
    let method = field_text(node, "method", parsed)?;
    let receiver = node.child_by_field_name("receiver");
    let is_path = |part: &Node| {
        matches!(
            part.kind_name(),
            "identifier" | "constant" | "scope_resolution" | "self" | "instance_variable"
        )
    };
    let name = match receiver.filter(is_path) {
        Some(receiver) => format!("{}.{method}", parsed.text_of(receiver)),
        None => method.clone(),
    };
    Some(CallSite {
        name: Some(name),
        method: receiver.is_some().then_some(method),
        receiver,
        arguments: arguments_of(node)
            .into_iter()
            .map(|element| argument(element, parsed))
            .collect(),
    })
}

/// The text of a string literal with nothing interpolated.
fn plain_string(node: Node, parsed: &ParsedSource) -> Option<String> {
    (node.kind_name() == "string")
        .then(|| named_children(node))
        .and_then(|parts| match parts.as_slice() {
            [content] if content.kind_name() == "string_content" => Some(parsed.text_of(*content)),
            _ => None,
        })
}

/// The file a `require`, `require_relative`, or `load` call names.
///
/// decision: a name built at run time names no file and is no import. A constant that Rails
/// autoloads has no `require` at all, so it is not seen.
pub fn import_info(node: Node, parsed: &ParsedSource) -> Vec<ImportInfo> {
    if node.kind_name() != CALL || node.child_by_field_name("receiver").is_some() {
        return Vec::new();
    }
    let method = field_text(node, "method", parsed).unwrap_or_default();
    if !matches!(method.as_str(), "require" | REQUIRE_RELATIVE | "load") {
        return Vec::new();
    }
    let Some(path) = arguments_of(node)
        .first()
        .and_then(|first| plain_string(*first, parsed))
    else {
        return Vec::new();
    };
    let source = if method == REQUIRE_RELATIVE && !path.starts_with('.') {
        format!("./{path}")
    } else {
        path
    };
    vec![ImportInfo {
        kind: ImportKind::Header,
        source,
        bindings: Vec::new(),
    }]
}

pub fn is_import(node: Node, parsed: &ParsedSource) -> bool {
    !import_info(node, parsed).is_empty()
}

/// Whether a required name is part of Ruby's standard library.
pub fn is_standard_library_import(source: &str) -> bool {
    const LIBRARIES: &[&str] = &[
        "English",
        "abbrev",
        "base64",
        "benchmark",
        "bigdecimal",
        "csv",
        "date",
        "delegate",
        "digest",
        "erb",
        "etc",
        "fiber",
        "fileutils",
        "find",
        "forwardable",
        "io",
        "ipaddr",
        "json",
        "logger",
        "monitor",
        "net",
        "observer",
        "open-uri",
        "open3",
        "openssl",
        "optparse",
        "ostruct",
        "pathname",
        "pp",
        "rbconfig",
        "securerandom",
        "set",
        "shellwords",
        "singleton",
        "socket",
        "stringio",
        "strscan",
        "tempfile",
        "time",
        "timeout",
        "tmpdir",
        "uri",
        "yaml",
        "zlib",
    ];
    let library = source.split('/').next().unwrap_or(source);
    LIBRARIES.contains(&library)
}

#[cfg(all(test, feature = "ruby"))]
mod tests {
    use crate::detectors::impedance_mismatch::impedance_mismatch;
    use crate::detectors::test_support::ruby_findings;
    use crate::options::Options;

    #[test]
    fn a_method_call_is_not_an_import() {
        let source = "a.b\nc.d\ne.f\nputs g\n";
        assert!(ruby_findings(impedance_mismatch, source, &Options::default()).is_empty());
    }

    /// The call a probe makes, apart from the definition it calls.
    struct Call(&'static str);

    /// How many findings a definition gives when three calls pass it the same conversion.
    fn mismatches(definition: &str, call: Call) -> usize {
        let calls = format!("{}\n", call.0).repeat(3);
        let source = format!("class A\n{definition}\ndef run\n{calls}end\nend\n");
        ruby_findings(impedance_mismatch, &source, &Options::default()).len()
    }

    #[test]
    fn a_method_is_called_by_its_plain_name_or_on_self() {
        let definition = "def load(w, n)\nw\nend";
        assert_eq!(mismatches(definition, Call("load(w, canonical(a))")), 1);
        assert_eq!(
            mismatches(definition, Call("self.load(w, canonical(a))")),
            1
        );
        assert_eq!(mismatches("", Call("load(w, canonical(a))")), 0);
    }

    #[test]
    fn a_call_must_pass_the_number_of_arguments_a_method_takes() {
        let call = "load(w, canonical(a))";
        assert_eq!(mismatches("def load(w) = w", Call(call)), 0);
        assert_eq!(mismatches("def load(w, n) = w", Call(call)), 1);
        for varying in ["w, n, o = 1", "w, n, o: 1", "w, *rest", "w, n, **rest"] {
            let definition = format!("def load({varying})\nw\nend");
            assert_eq!(mismatches(&definition, Call(call)), 1, "{varying}");
        }
    }

    #[test]
    fn a_block_argument_is_not_counted() {
        let definition = "def load(w, n, &block)\nw\nend";
        assert_eq!(
            mismatches(definition, Call("load(w, canonical(a), &block)")),
            1
        );
    }
}
