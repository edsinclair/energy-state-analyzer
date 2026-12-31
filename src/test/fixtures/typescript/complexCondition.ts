// Complex boolean expressions: one expression that combines too many && / || operators.

// The flags a chain reads. A record keeps the signature free of a run of boolean parameters.
type Flags = {
    first: boolean;
    second: boolean;
    third: boolean;
    fourth: boolean;
    fifth: boolean;
};

// Positive: four operators of one kind, over the bar of three.
export function singleOperatorChainOverTheBar(flags: Flags): boolean {
    return flags.first && flags.second && flags.third && flags.fourth && flags.fifth;
}

// Positive: three operators, but a mix, so the weight is four.
export function mixedOperatorsOverTheBar(flags: Flags): boolean {
    return flags.first && flags.second || flags.third && flags.fourth;
}

// Negative: three operators is not over the bar.
export function singleOperatorChainUnderTheBar(flags: Flags): boolean {
    return flags.first && flags.second && flags.third && flags.fourth;
}

// Negative: two operators, mixed or not, are under the bar.
export function mixedOperatorsUnderTheBar(flags: Flags): boolean {
    return flags.first && flags.second || flags.third;
}

// Parentheses continue one expression: the three operators and the mix make one finding.
export function parenthesesDoNotSplit(flags: Flags): boolean {
    return (flags.first && flags.second) || (flags.third && flags.fourth);
}

// The callback holds an expression of its own; the call around it does not join it to anything.
export function nestedCallableCountsSeparately(flags: Flags): boolean {
    const chosen = () => flags.first && flags.second && flags.third && flags.fourth && flags.fifth;
    return chosen() && flags.second;
}

// A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
// expression of the same weight.
export function aLongEqualityChainStillFires(flags: Flags): boolean {
    return (
        flags.first === flags.second &&
        flags.second === flags.third &&
        flags.third === flags.first &&
        flags.first !== flags.second &&
        flags.second !== flags.third
    );
}