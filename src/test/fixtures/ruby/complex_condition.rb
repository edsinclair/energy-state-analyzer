# Complex boolean expressions: one expression that combines too many && / || operators.

# Positive: four operators of one kind, over the bar of three.
def single_operator_chain_over_the_bar(first, second, third, fourth, fifth)
  # Four operators of one kind.
  first && second && third && fourth && fifth
end

# Positive: three operators, but a mix, so the weight is four.
def mixed_operators_over_the_bar(first, second, third, fourth)
  first && second || third && fourth
end

# Negative: three operators is not over the bar.
def single_operator_chain_under_the_bar(first, second, third, fourth)
  first && second && third && fourth
end

# Negative: two operators, mixed or not, are under the bar.
def mixed_operators_under_the_bar(first, second, third)
  first && second || third
end

# The block holds an expression of its own; the call around it does not join it to anything.
def nested_callable_counts_separately(first, second, third, fourth, fifth)
  chosen = -> { first && second && third && fourth && fifth }
  chosen.call && second
end

# A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
# expression of the same weight.
def a_long_equality_chain_still_fires(first, second, third)
  first == second && second == third && third == first && first != second && second != third
end