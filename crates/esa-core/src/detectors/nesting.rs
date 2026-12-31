//! # Nesting
//!
//! Reports control-flow nodes that sit inside more enclosing control-flow nodes than the configured
//! threshold allows.

use super::callables::{Measure, MeasuredRule, finding_above};
use esa_grammars::Node;

use crate::analyze::Document;
use crate::traversal::{Step, is_one_of, walk};
use crate::violation::{Rule, Violation};

/// Report every control node whose depth, the number of control nodes enclosing it, exceeds the
/// medium threshold; severity is high when the depth also exceeds the high threshold.
///
/// invariant: findings are in source order — a control node reports before the control nodes
/// nested in it, and siblings report left to right.
/// invariant: the depth compared is the node's incoming depth, so the outermost control node has
/// depth 0 and the default medium threshold of 3 first reports the fifth level.
/// invariant: the `if` of an `else if` is neither counted nor reported, so its body is as deep as
/// the body of the first branch.
pub fn nesting(document: &Document) -> Vec<Violation> {
    let rule = MeasuredRule {
        rule: Rule::Nesting,
        thresholds: document.options.nesting,
        message: |depth, _| {
            format!(
                "Excessive nesting depth: {depth}. Consider extracting the innermost block into a named function."
            )
        },
    };
    let language = document.language;
    let flat_kinds = (language.flat_nesting_kinds)(document.file_name);
    let is_control = |node: Node| {
        is_one_of(node, language.nesting_control_kinds)
            && !is_one_of(node, flat_kinds)
            && !(language.is_else_if)(node)
    };
    let mut depth: i64 = 0;
    let mut findings = Vec::new();

    for step in walk(document.parsed.tree().root_node()) {
        match step {
            Step::Enter(node) if is_control(node) => {
                let measure = Measure {
                    value: depth,
                    hotspots: Vec::new(),
                };
                findings.extend(finding_above(document, &rule, node, measure));
                depth += 1;
            }
            Step::Leave(node) if is_control(node) => depth -= 1,
            Step::Enter(_) | Step::Leave(_) => {}
        }
    }
    findings
}

#[cfg(all_languages)]
#[cfg(test)]
mod tests {
    use esa_grammars::{Grammar, ParsedSource};

    use super::*;
    use crate::detectors::test_support::{Reported, findings_in};
    use crate::languages::adapter_for;
    use crate::options::{Options, Thresholds};
    use crate::violation::Severity;

    fn findings(source: &str, options: &Options) -> Vec<(usize, usize, Severity, String)> {
        let parsed = ParsedSource::parse(Grammar::Python, source).unwrap();
        let language = adapter_for(Grammar::Python);
        nesting(&Document {
            file_name: "module.py",
            source,
            parsed: &parsed,
            language,
            options,
        })
        .into_iter()
        .map(|finding| {
            (
                finding.line,
                finding.column,
                finding.severity,
                finding.message,
            )
        })
        .collect()
    }

    /// `levels` nested `if` statements, one per line, each indented one space further.
    fn nested_ifs(levels: usize) -> String {
        let lines: Vec<String> = (0..levels)
            .map(|level| format!("{}if x:", " ".repeat(level)))
            .collect();
        format!("{}\n{}pass\n", lines.join("\n"), " ".repeat(levels))
    }

    /// The grammar and file name a test source is read as.
    #[derive(Clone, Copy)]
    struct Module(Grammar, &'static str);

    /// The depth of every control node below the top level, in source order.
    fn depths(Module(grammar, file_name): Module, source: &str) -> Vec<i64> {
        let options = Options {
            nesting: Thresholds {
                medium: 0,
                high: 100,
            },
            ..Options::default()
        };
        findings_in(grammar, file_name, nesting, source, &options)
            .iter()
            .map(Reported::number)
            .collect()
    }

    /// An `if` with six `else if` branches, spelled alike in the six brace languages.
    fn seven_branches() -> String {
        let links: Vec<String> = (1..=7)
            .map(|value| format!("if (x == {value}) {{ }}"))
            .collect();
        links.join(" else ")
    }

    /// The chain tests of one brace language; `before` and `after` surround a loop body.
    macro_rules! brace_language {
        ($name:ident, $grammar:ident, $file:literal, $before:literal, $after:literal) => {
            mod $name {
                use super::*;

                fn wrapped(body: &str) -> String {
                    format!("{} {body} {}", $before, $after)
                }

                fn body_depths(body: &str) -> Vec<i64> {
                    depths(Module(Grammar::$grammar, $file), &wrapped(body))
                }

                #[test]
                fn a_seven_branch_chain_is_clean() {
                    let found = findings_in(
                        Grammar::$grammar,
                        $file,
                        nesting,
                        &wrapped(&seven_branches()),
                        &Options::default(),
                    );
                    assert_eq!(found, []);
                }

                #[test]
                fn a_braced_else_if_is_a_level() {
                    let body = "if (x == 1) { } else { if (x == 2) { } }";
                    assert_eq!(body_depths(body), [1, 2]);
                }

                #[test]
                fn every_branch_has_the_same_depth() {
                    let body = "if (x == 1) { while (a) { } } else if (x == 2) { while (b) { } } else if (x == 3) { } else { while (c) { } }";
                    assert_eq!(body_depths(body), [1, 2, 2, 2]);
                }

                #[test]
                fn a_comment_between_else_and_if_keeps_the_chain() {
                    let body = "if (x == 1) { } else /* c */ if (x == 2) { } else // d\nif (x == 3) { }";
                    assert_eq!(body_depths(body), [1]);
                }
            }
        };
    }

    brace_language!(
        cpp,
        Cpp,
        "module.cpp",
        "void f(int x) { while (true) {",
        "} }"
    );
    brace_language!(
        csharp,
        CSharp,
        "Module.cs",
        "class C { void F(int x) { while (true) {",
        "} } }"
    );
    brace_language!(
        javascript,
        JavaScript,
        "module.js",
        "function f(x) { while (true) {",
        "} }"
    );
    brace_language!(
        typescript,
        TypeScript,
        "module.ts",
        "function f(x: number) { while (true) {",
        "} }"
    );
    brace_language!(
        kotlin,
        Kotlin,
        "Module.kt",
        "fun f(x: Int) { while (true) {",
        "} }"
    );
    brace_language!(
        rust,
        Rust,
        "module.rs",
        "fn f(x: i32) { while true {",
        "} }"
    );

    #[test]
    fn a_python_elif_chain_is_clean_and_level() {
        let source = "while true:
    if x == 1:
        while a:
            pass
    elif x == 2:
        while b:
            pass
    elif x == 3:
        pass
    elif x == 4:
        pass
    elif x == 5:
        pass
    elif x == 6:
        pass
    elif x == 7:
        pass
    else:
        while c:
            pass
";

        assert_eq!(findings(source, &Options::default()), []);
        assert_eq!(
            depths(Module(Grammar::Python, "module.py"), source),
            [1, 2, 2, 2]
        );
    }

    #[test]
    fn a_ruby_elsif_chain_is_clean_and_level() {
        let source = "while true
  if x == 1
    while a
    end
  elsif x == 2
    while b
    end
  elsif x == 3
  elsif x == 4
  elsif x == 5
  elsif x == 6
  elsif x == 7
  else
    while c
    end
  end
end
";
        let found = findings_in(
            Grammar::Ruby,
            "module.rb",
            nesting,
            source,
            &Options::default(),
        );

        assert_eq!(found, []);
        assert_eq!(
            depths(Module(Grammar::Ruby, "module.rb"), source),
            [1, 2, 2, 2]
        );
    }

    fn fsharp_depths(source: &str) -> Vec<i64> {
        depths(Module(Grammar::FSharp, "Module.fs"), source)
    }

    #[test]
    fn an_fsharp_elif_chain_is_level() {
        let source = "let f x =
    while true do
        if x = 1 then
            while a do ()
        elif x = 2 then
            while b do ()
        elif x = 3 then
            ()
        else
            while c do ()
";

        assert_eq!(fsharp_depths(source), [1, 2, 2, 2]);
    }

    #[test]
    fn an_fsharp_one_line_else_if_chain_is_level() {
        let source = "let f x =
    while true do
        if x = 1 then
            while a do ()
        else if x = 2 then
            while b do ()
        else if x = 3 then
            ()
        else
            while c do ()
";

        assert_eq!(fsharp_depths(source), [1, 2, 2, 2]);
    }

    #[test]
    fn an_fsharp_if_indented_under_its_else_is_a_level() {
        let source = "let f x =
    while true do
        if x = 1 then
            ()
        else
            if x = 2 then
                ()
";

        assert_eq!(fsharp_depths(source), [1, 2]);
    }

    #[test]
    fn an_fsharp_if_indented_under_an_else_left_of_its_if_is_a_level() {
        let source = "let f x =
    while true do
        let r = (if x = 1 then 1
        else
            if x = 2 then 2 else 3)
        ()
";

        assert_eq!(fsharp_depths(source), [1, 2]);
    }

    #[test]
    fn an_fsharp_unindented_if_after_else_continues_the_chain() {
        let source = "let f x =
    while true do
        if x = 1 then
            ()
        else
        if x = 2 then
            ()
";

        assert_eq!(fsharp_depths(source), [1]);
    }

    #[test]
    fn an_fsharp_if_after_a_comment_on_the_else_line_continues_the_chain() {
        let source = "let f x =
    while true do
        if x = 1 then ()
        else (* c *) if x = 2 then ()
";

        assert_eq!(fsharp_depths(source), [1]);
    }

    #[test]
    fn a_chain_too_deep_reports_once_at_its_first_if() {
        let source = format!(
            "function f(x: number) {{ {}{}{} }}",
            "while (a) { ".repeat(4),
            seven_branches(),
            " }".repeat(4)
        );
        let found = findings_in(
            Grammar::TypeScript,
            "module.ts",
            nesting,
            &source,
            &Options::default(),
        );
        let columns: Vec<usize> = found.iter().map(|finding| finding.column).collect();

        assert_eq!(columns, [source.find("if").unwrap()]);
    }

    #[test]
    fn a_loop_directly_after_else_is_a_level() {
        let source = "function f(x: number) { while (a) { if (x) { } else while (y) { } } }";

        assert_eq!(
            depths(Module(Grammar::TypeScript, "module.ts"), source),
            [1, 2]
        );
    }

    #[test]
    fn a_kotlin_if_in_the_else_branch_of_a_when_is_a_level() {
        let source =
            "fun f(x: Int) { while (true) { when { x == 1 -> { } else -> if (x == 2) { } } } }";

        assert_eq!(depths(Module(Grammar::Kotlin, "Module.kt"), source), [1, 2]);
    }

    #[test]
    fn nothing_is_reported_up_to_the_medium_threshold() {
        assert_eq!(findings(&nested_ifs(4), &Options::default()), []);
    }

    #[test]
    fn deeper_levels_report_in_source_order_and_escalate_past_the_high_threshold() {
        let reported = findings(&nested_ifs(7), &Options::default());

        assert_eq!(
            reported,
            [
                (
                    4,
                    4,
                    Severity::Medium,
                    "Excessive nesting depth: 4. Consider extracting the innermost block into a named function.".to_owned()
                ),
                (
                    5,
                    5,
                    Severity::Medium,
                    "Excessive nesting depth: 5. Consider extracting the innermost block into a named function.".to_owned()
                ),
                (
                    6,
                    6,
                    Severity::High,
                    "Excessive nesting depth: 6. Consider extracting the innermost block into a named function.".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn depth_falls_again_after_a_nested_block_ends() {
        let source = format!("{}if y:\n pass\n", nested_ifs(5));
        let reported = findings(&source, &Options::default());

        assert_eq!(
            reported.len(),
            1,
            "the trailing top-level `if` is at depth 0"
        );
    }

    #[test]
    fn thresholds_come_from_the_options() {
        let strict = Options {
            nesting: Thresholds { medium: 0, high: 1 },
            ..Options::default()
        };
        let severities: Vec<Severity> = findings(&nested_ifs(3), &strict)
            .into_iter()
            .map(|f| f.2)
            .collect();

        assert_eq!(severities, [Severity::Medium, Severity::High]);
    }
}
