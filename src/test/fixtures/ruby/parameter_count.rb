# clean — a block parameter is not counted
def five(a, b, c, d, e, &block); end

# flagged parameters — every other kind counts
def six(a, b = 1, *c, d:, e: 2, **f); end
