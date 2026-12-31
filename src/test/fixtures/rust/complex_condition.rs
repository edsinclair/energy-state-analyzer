//! Complex boolean expressions: one expression that combines too many `&&` / `||` operators.

/// The flags a chain reads. A record keeps the signature free of a run of boolean parameters.
struct Flags {
    first: bool,
    second: bool,
    third: bool,
    fourth: bool,
    fifth: bool,
}

/// A run of one operator over the bar reports at the expression's outermost operator.
fn single_operator_chain_over_the_bar(flags: Flags) -> bool {
    flags.first && flags.second && flags.third && flags.fourth && flags.fifth
}

/// Three operators, but a mix, so the weight is four and the expression reports.
fn mixed_operators_over_the_bar(flags: Flags) -> bool {
    flags.first && flags.second || flags.third && flags.fourth
}

/// Three operators is not over the bar.
fn single_operator_chain_under_the_bar(flags: Flags) -> bool {
    flags.first && flags.second && flags.third && flags.fourth
}

/// Two operators, mixed or not, are under the bar.
fn mixed_operators_under_the_bar(flags: Flags) -> bool {
    flags.first && flags.second || flags.third
}

/// Parentheses continue one expression: the three operators and the mix make one finding.
fn parentheses_do_not_split(flags: Flags) -> bool {
    (flags.first && flags.second) || (flags.third && flags.fourth)
}

/// The closure holds an expression of its own: five clauses joined by `&&`, reported on their
/// own rather than joined to the `filter` call around them.
fn an_iterator_closure_with_a_long_condition(items: Vec<bool>, flags: Flags) -> Vec<bool> {
    items
        .into_iter()
        .filter(|value| {
            *value
                && !flags.first
                && flags.second
                && !flags.third
                && flags.fourth
                && !flags.fifth
        })
        .collect()
}

/// A closure inside an expression is counted on its own, not joined to the outer run.
fn nested_callable_counts_separately(flags: Flags) -> bool {
    let chosen = || {
        flags.first && flags.second && flags.third && flags.fourth && flags.fifth
    };
    chosen() && flags.second
}

/// A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
/// expression of the same weight.
fn a_long_equality_chain_still_fires(flags: Flags) -> bool {
    flags.first == flags.second
        && flags.second == flags.third
        && flags.third == flags.first
        && flags.first != flags.second
        && flags.second != flags.third
}