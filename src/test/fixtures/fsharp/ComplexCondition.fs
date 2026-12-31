module ComplexCondition

// Complex boolean expressions: one expression that combines too many && / || operators.

/// Positive: four operators of one kind, over the bar of three.
let singleOperatorChainOverTheBar first second third fourth fifth =
    first && second && third && fourth && fifth

/// Positive: three operators, but a mix, so the weight is four.
let mixedOperatorsOverTheBar first second third fourth =
    first && second || third && fourth

/// Negative: three operators is not over the bar.
let singleOperatorChainUnderTheBar first second third fourth =
    first && second && third && fourth

/// Negative: two operators, mixed or not, are under the bar.
let mixedOperatorsUnderTheBar first second third =
    first && second || third

/// Parentheses continue one expression: the three operators and the mix make one finding.
let parenthesesDoNotSplit first second third fourth =
    (first && second) || (third && fourth)

/// The lambda holds an expression of its own; the invoke around it does not join it to anything.
let nestedCallableCountsSeparately first second third fourth fifth =
    let chosen = fun () -> first && second && third && fourth && fifth
    chosen () && second

/// A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
/// expression of the same weight.
let aLongEqualityChainStillFires first second third =
    first = second && second = third && third = first && first <> second && second <> third