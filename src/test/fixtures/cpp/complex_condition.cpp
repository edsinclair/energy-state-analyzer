// Complex boolean expressions: one expression that combines too many && / || operators.

// The flags a chain reads. A record keeps the signature free of a run of boolean parameters.
struct Flags
{
    bool first;
    bool second;
    bool third;
    bool fourth;
    bool fifth;
};

// Positive: four operators of one kind, over the bar of three.
bool single_operator_chain_over_the_bar(const Flags& flags)
{
    return flags.first && flags.second && flags.third && flags.fourth && flags.fifth;
}

// Positive: three operators, but a mix, so the weight is four.
bool mixed_operators_over_the_bar(const Flags& flags)
{
    return flags.first && flags.second || flags.third && flags.fourth;
}

// Negative: three operators is not over the bar.
bool single_operator_chain_under_the_bar(const Flags& flags)
{
    return flags.first && flags.second && flags.third && flags.fourth;
}

// Negative: two operators, mixed or not, are under the bar.
bool mixed_operators_under_the_bar(const Flags& flags)
{
    return flags.first && flags.second || flags.third;
}

// Parentheses continue one expression: the three operators and the mix make one finding.
bool parentheses_do_not_split(const Flags& flags)
{
    return (flags.first && flags.second) || (flags.third && flags.fourth);
}

// The lambda holds an expression of its own; the call around it does not join it to anything.
bool nested_callable_counts_separately(const Flags& flags)
{
    auto chosen = [&]() { return flags.first && flags.second && flags.third && flags.fourth && flags.fifth; };
    return chosen() && flags.second;
}

// A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
// expression of the same weight.
bool a_long_equality_chain_still_fires(const Flags& flags)
{
    return flags.first == flags.second && flags.second == flags.third && flags.third == flags.first && flags.first != flags.second && flags.second != flags.third;
}