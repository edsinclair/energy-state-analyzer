//! # JavaScript
//!
//! JavaScript and JSX are read by the TSX grammar, so they are TypeScript's adapter with advice
//! that asks for no type syntax. A rule that reads a type annotation finds none and stays silent.

use esa_grammars::Grammar;

use super::TYPESCRIPT;
use crate::languages::LanguageAdapter;

/// TypeScript's adapter, worded for a language without type annotations.
const JAVASCRIPT: LanguageAdapter = LanguageAdapter {
    grammar: Grammar::JavaScript,
    parameter_grouping: "Group related parameters into one object parameter, or split the function.",
    distinct_type_advice: "a small class that wraps the value",
    validated_type_advice: "returning the parsed value from a parsing function",
    closed_set_advice: "a frozen object of named constants",
    ..TYPESCRIPT
};

pub static ADAPTER: LanguageAdapter = JAVASCRIPT;

/// The same adapter for `.jsx` files, which editors name as a language of their own.
pub static JSX_ADAPTER: LanguageAdapter = LanguageAdapter {
    grammar: Grammar::Jsx,
    ..JAVASCRIPT
};

#[cfg(all(test, feature = "typescript"))]
mod tests {
    use crate::detectors::cyclomatic::cyclomatic;
    use crate::detectors::parameter_count::parameter_count;
    use crate::detectors::parse_dont_validate::parse_dont_validate;
    use crate::detectors::primitive_obsession::primitive_obsession;
    use crate::detectors::test_support::javascript_findings;
    use crate::options::Options;

    #[test]
    fn untyped_parameters_are_counted() {
        let source = "function f(a, b = 1, { c }, [d], e, ...rest) {}\n";

        let found = javascript_findings(parameter_count, source, &Options::default());

        assert_eq!(found[0].number(), 6);
        assert!(!found[0].message.contains("interface"));
    }

    #[test]
    fn a_bound_arrow_is_a_callable_of_its_own() {
        let mut options = Options::default();
        options.cyclomatic.medium = 0;

        let found = javascript_findings(cyclomatic, "const go = (x) => (x ? 1 : 2);\n", &options);

        assert_eq!(found.len(), 1);
    }

    #[test]
    fn parameters_without_annotations_raise_no_primitive_obsession() {
        let source =
            "function move(from, to, isForced = false) { if (isForced) { a(); } else { b(); } }\n";

        let found = javascript_findings(primitive_obsession, source, &Options::default());

        assert_eq!(found, []);
    }

    #[test]
    fn a_validator_is_advised_without_naming_a_type() {
        let source = "function check(name) { if (!name) { throw new Error(); } }\n";

        let found = javascript_findings(parse_dont_validate, source, &Options::default());

        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("returning the parsed value"));
        assert!(!found[0].message.contains("type made only"));
    }
}
