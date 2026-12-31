// clean — not flagged by nesting: an else-if chain is one level
fn clean_else_if_chain(items: &[i32]) -> i32 {
    let mut total = 0;
    for &item in items {
        if item == 1 {
            total += 1;
        } else if item == 2 {
            total += 2;
        } else if item == 3 {
            total += 3;
        } else if item == 4 {
            total += 4;
        } else if item == 5 {
            total += 5;
        } else if item == 6 {
            total += 6;
        } else if item == 7 {
            total += 7;
        }
    }
    total
}

// flagged — nesting (medium): an if inside braces after else is a level
fn flagged_nested_else(items: &[i32]) -> i32 {
    let mut total = 0;
    for &item in items {
        if item == 1 {
            total += 1;
        } else {
            if item == 2 {
                total += 2;
            } else {
                if item == 3 {
                    total += 3;
                } else {
                    if item == 4 {
                        total += 4;
                    }
                }
            }
        }
    }
    total
}
