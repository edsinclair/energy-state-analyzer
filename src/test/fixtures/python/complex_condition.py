"""Complex boolean expressions: one expression that combines too many && / || operators."""


def single_operator_chain_over_the_bar(first, second, third, fourth, fifth):
    # Positive: four operators of one kind, over the bar of three.
    return first and second and third and fourth and fifth


def mixed_operators_over_the_bar(first, second, third, fourth):
    # Positive: three operators, but a mix, so the weight is four.
    return first and second or third and fourth


def single_operator_chain_under_the_bar(first, second, third, fourth):
    # Negative: three operators is not over the bar.
    return first and second and third and fourth


def mixed_operators_under_the_bar(first, second, third):
    # Negative: two operators, mixed or not, are under the bar.
    return first and second or third


def parentheses_do_not_split(first, second, third, fourth):
    # Negative on the halves, positive on the whole: parentheses continue one expression, so
    # the three operators and the mix make one finding at the ||.
    return (first and second) or (third and fourth)


def nested_callable_counts_separately(first, second, third, fourth, fifth):
    # The outer expression has one operator and reports nothing; the lambda body has four and
    # reports one of its own.
    chosen = lambda: first and second and third and fourth and fifth
    return chosen() and second


def a_long_equality_chain_still_fires(first, second, third, fourth, fifth):
    # A field-by-field equality chain is a run of one operator: it fires, but ranks below a
    # mixed expression of the same weight.
    return (
        first == second
        and third == fourth
        and fifth == first
        and second == third
        and fourth == fifth
    )


def is_allowed_character(character):
    # A run of one operator over a small set of values, the shape that reads as data.
    return (
        character == "a"
        or character == "b"
        or character == "c"
        or character == "d"
        or character == "e"
    )