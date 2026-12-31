// Complex boolean expressions: one expression that combines too many && / || operators.

// Positive: four operators of one kind, over the bar of three.
export function singleOperatorChainOverTheBar(first, second, third, fourth, fifth) {
    return first && second && third && fourth && fifth;
}

// Positive: three operators, but a mix, so the weight is four.
export function mixedOperatorsOverTheBar(first, second, third, fourth) {
    return first && second || third && fourth;
}

// Negative: three operators is not over the bar.
export function singleOperatorChainUnderTheBar(first, second, third, fourth) {
    return first && second && third && fourth;
}

// Negative: two operators, mixed or not, are under the bar.
export function mixedOperatorsUnderTheBar(first, second, third) {
    return first && second || third;
}

// A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
// expression of the same weight.
export function aLongEqualityChainStillFires(first, second, third) {
    return (
        first === second && second === third && third === first && first !== second && second !== third
    );
}