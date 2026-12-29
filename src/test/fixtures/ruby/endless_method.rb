# clean — an endless method with a parenthesised call
def with_parens = raise(NotImplementedError)

# flagged syntax-error — limitation: the grammar does not read a call without them
def without_parens = raise NotImplementedError
