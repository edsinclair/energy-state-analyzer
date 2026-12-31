// Complex boolean expressions in a component: one expression that combines too many operators.

// The flags a chain reads. A record keeps the signature free of a run of boolean parameters.
type Flags = {
    first: boolean;
    second: boolean;
    third: boolean;
    fourth: boolean;
    fifth: boolean;
};

// Positive: four operators of one kind, over the bar of three.
export function SingleOperatorChainOverTheBar({ flags }: { flags: Flags }) {
    return flags.first && flags.second && flags.third && flags.fourth && flags.fifth;
}

// Positive: three operators, but a mix, so the weight is four.
export function MixedOperatorsOverTheBar({ flags }: { flags: Flags }) {
    return flags.first && flags.second || flags.third && flags.fourth;
}

// Negative: three operators is not over the bar.
export function SingleOperatorChainUnderTheBar({ flags }: { flags: Flags }) {
    return flags.first && flags.second && flags.third && flags.fourth;
}

// The callback holds an expression of its own; the call around it does not join it to anything.
export function NestedCallableCountsSeparately({ flags }: { flags: Flags }) {
    const chosen = () => flags.first && flags.second && flags.third && flags.fourth && flags.fifth;
    return chosen() && flags.second;
}