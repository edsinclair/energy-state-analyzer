// Complex boolean expressions: one expression that combines too many && / || operators.

// The flags a chain reads. A record keeps the signature free of a run of boolean parameters.
public class Flags
{
    public bool First { get; set; }
    public bool Second { get; set; }
    public bool Third { get; set; }
    public bool Fourth { get; set; }
    public bool Fifth { get; set; }
}

public class ComplexCondition
{
    // Positive: four operators of one kind, over the bar of three.
    public bool SingleOperatorChainOverTheBar(Flags flags)
    {
        return flags.First && flags.Second && flags.Third && flags.Fourth && flags.Fifth;
    }

    // Positive: three operators, but a mix, so the weight is four.
    public bool MixedOperatorsOverTheBar(Flags flags)
    {
        return flags.First && flags.Second || flags.Third && flags.Fourth;
    }

    // Negative: three operators is not over the bar.
    public bool SingleOperatorChainUnderTheBar(Flags flags)
    {
        return flags.First && flags.Second && flags.Third && flags.Fourth;
    }

    // Negative: two operators, mixed or not, are under the bar.
    public bool MixedOperatorsUnderTheBar(Flags flags)
    {
        return flags.First && flags.Second || flags.Third;
    }

    // The lambda holds an expression of its own; the invoke around it does not join it to anything.
    public bool NestedCallableCountsSeparately(Flags flags)
    {
        Func<bool> chosen = () => flags.First && flags.Second && flags.Third && flags.Fourth && flags.Fifth;
        return chosen.Invoke() && flags.Second;
    }

    // A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
    // expression of the same weight.
    public bool ALongEqualityChainStillFires(Flags flags)
    {
        return flags.First == flags.Second && flags.Second == flags.Third && flags.Third == flags.First && flags.First != flags.Second && flags.Second != flags.Third;
    }
}