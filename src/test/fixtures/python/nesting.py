# clean — not flagged by nesting
def cleanShallowNesting(x):
    if x > 0:
        if x > 10:
            return x
    return 0


# flagged — nesting (medium)
def flaggedDeepNesting(x):
    if x > 0:
        if x > 1:
            if x > 2:
                if x > 3:
                    if x > 4:
                        return x
    return 0


# flagged — nesting (high)
def flaggedSevereNesting(x):
    if x > 0:
        if x > 1:
            if x > 2:
                if x > 3:
                    if x > 4:
                        if x > 5:
                            if x > 6:
                                return x
    return 0


# flagged — nesting
def flaggedTryNesting(x):
    try:
        try:
            try:
                try:
                    try:
                        return x
                    except Exception:
                        return 0
                except Exception:
                    return 0
            except Exception:
                return 0
        except Exception:
            return 0
    except Exception:
        return 0


# clean — not flagged by nesting: an elif chain is one level
def cleanElifChain(items):
    total = 0
    for item in items:
        if item == 1:
            total += 1
        elif item == 2:
            total += 2
        elif item == 3:
            total += 3
        elif item == 4:
            total += 4
        elif item == 5:
            total += 5
        elif item == 6:
            total += 6
        elif item == 7:
            total += 7
    return total


# flagged — nesting (medium): an if inside an else block is a level
def flaggedNestedElse(items):
    total = 0
    for item in items:
        if item == 1:
            total += 1
        else:
            if item == 2:
                total += 2
            else:
                if item == 3:
                    total += 3
                else:
                    if item == 4:
                        total += 4
    return total
