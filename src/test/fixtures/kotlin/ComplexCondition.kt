// Complex boolean expressions: one expression that combines too many && / || operators.

// The flags a chain reads. A record keeps the signature free of a run of boolean parameters.
data class Flags(
    val first: Boolean,
    val second: Boolean,
    val third: Boolean,
    val fourth: Boolean,
    val fifth: Boolean,
)

// Positive: four operators of one kind, over the bar of three.
fun singleOperatorChainOverTheBar(flags: Flags): Boolean {
    return flags.first && flags.second && flags.third && flags.fourth && flags.fifth
}

// Positive: three operators, but a mix, so the weight is four.
fun mixedOperatorsOverTheBar(flags: Flags): Boolean {
    return flags.first && flags.second || flags.third && flags.fourth
}

// Negative: three operators is not over the bar.
fun singleOperatorChainUnderTheBar(flags: Flags): Boolean {
    return flags.first && flags.second && flags.third && flags.fourth
}

// Negative: two operators, mixed or not, are under the bar.
fun mixedOperatorsUnderTheBar(flags: Flags): Boolean {
    return flags.first && flags.second || flags.third
}

// The lambda holds an expression of its own; the call around it does not join it to anything.
fun nestedCallableCountsSeparately(flags: Flags): Boolean {
    val chosen = { flags.first && flags.second && flags.third && flags.fourth && flags.fifth }
    return chosen() && flags.second
}

// A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
// expression of the same weight.
fun aLongEqualityChainStillFires(flags: Flags): Boolean {
    return flags.first == flags.second && flags.second == flags.third && flags.third == flags.first && flags.first != flags.second && flags.second != flags.third
}