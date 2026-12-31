// clean — not flagged by nesting
int cleanShallowNesting(int x) {
    if (x > 0) {
        if (x > 10) {
            return x;
        }
    }
    return 0;
}

// flagged — nesting (medium)
int flaggedDeepNesting(int x) {
    if (x > 0) {
        if (x > 1) {
            if (x > 2) {
                if (x > 3) {
                    if (x > 4) {
                        return x;
                    }
                }
            }
        }
    }
    return 0;
}

// flagged — nesting (high)
int flaggedSevereNesting(int x) {
    if (x > 0) {
        if (x > 1) {
            if (x > 2) {
                if (x > 3) {
                    if (x > 4) {
                        if (x > 5) {
                            if (x > 6) {
                                return x;
                            }
                        }
                    }
                }
            }
        }
    }
    return 0;
}

// flagged — nesting
int flaggedTryNesting(int x) {
    try {
        try {
            try {
                try {
                    try {
                        return x;
                    } catch (...) {
                        return 0;
                    }
                } catch (...) {
                    return 0;
                }
            } catch (...) {
                return 0;
            }
        } catch (...) {
            return 0;
        }
    } catch (...) {
        return 0;
    }
}

// clean — not flagged by nesting: an else-if chain is one level
int cleanElseIfChain(const std::vector<int>& items) {
    int total = 0;
    for (int item : items) {
        if (item == 1) {
            total += 1;
        } else if (item == 2) {
            total += 2;
        } else if (item == 3) {
            total += 3;
        } else if (item == 4) {
            total += 4;
        } else if (item == 5) {
            total += 5;
        } else if (item == 6) {
            total += 6;
        } else if (item == 7) {
            total += 7;
        }
    }
    return total;
}

// flagged — nesting (medium): an if inside braces after else is a level
int flaggedNestedElse(const std::vector<int>& items) {
    int total = 0;
    for (int item : items) {
        if (item == 1) {
            total += 1;
        } else {
            if (item == 2) {
                total += 2;
            } else {
                if (item == 3) {
                    total += 3;
                } else {
                    if (item == 4) {
                        total += 4;
                    }
                }
            }
        }
    }
    return total;
}
