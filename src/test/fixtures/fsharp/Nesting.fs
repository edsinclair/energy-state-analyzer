module Nesting

// clean — not flagged by nesting
let cleanShallowNesting (x: int) =
    if x > 0 then
        if x > 10 then x else 0
    else
        0

// flagged — nesting (medium)
let flaggedDeepNesting (x: int) =
    if x > 0 then
        if x > 1 then
            if x > 2 then
                if x > 3 then
                    if x > 4 then x else 0
                else
                    0
            else
                0
        else
            0
    else
        0

// flagged — nesting (high)
let flaggedSevereNesting (x: int) =
    if x > 0 then
        if x > 1 then
            if x > 2 then
                if x > 3 then
                    if x > 4 then
                        if x > 5 then
                            if x > 6 then x else 0
                        else
                            0
                    else
                        0
                else
                    0
            else
                0
        else
            0
    else
        0

// flagged — nesting
let flaggedTryNesting (x: int) =
    try
        try
            try
                try
                    try
                        x
                    with _ ->
                        0
                with _ ->
                    0
            with _ ->
                0
        with _ ->
            0
    with _ ->
        0

// clean — not flagged by nesting: an elif chain is one level
let cleanElifChain (items: int list) =
    for item in items do
        if item = 1 then
            printfn "1"
        elif item = 2 then
            printfn "2"
        elif item = 3 then
            printfn "3"
        elif item = 4 then
            printfn "4"
        elif item = 5 then
            printfn "5"
        elif item = 6 then
            printfn "6"
        elif item = 7 then
            printfn "7"

// clean — not flagged by nesting: a one-line else if chain is one level
let cleanElseIfChain (items: int list) =
    for item in items do
        if item = 1 then
            printfn "1"
        else if item = 2 then
            printfn "2"
        else if item = 3 then
            printfn "3"
        else if item = 4 then
            printfn "4"
        else if item = 5 then
            printfn "5"
        else if item = 6 then
            printfn "6"
        else if item = 7 then
            printfn "7"

// clean — not flagged by nesting: else with an unindented if on the next line continues the chain
let cleanUnindentedElseIfChain (items: int list) =
    for item in items do
        if item = 1 then
            printfn "1"
        else
        if item = 2 then
            printfn "2"
        else
        if item = 3 then
            printfn "3"
        else
        if item = 4 then
            printfn "4"
        else
        if item = 5 then
            printfn "5"

// clean — not flagged by nesting: a comment between else and if on one line keeps the chain
let cleanCommentedElseIfChain (items: int list) =
    for item in items do
        if item = 1 then printfn "1"
        else (* two *) if item = 2 then printfn "2"
        else (* three *) if item = 3 then printfn "3"
        else (* four *) if item = 4 then printfn "4"
        else (* five *) if item = 5 then printfn "5"

// flagged — nesting (medium): an if indented under its own else is a level
let flaggedNestedElse (items: int list) =
    for item in items do
        if item = 1 then
            printfn "1"
        else
            if item = 2 then
                printfn "2"
            else
                if item = 3 then
                    printfn "3"
                else
                    if item = 4 then
                        printfn "4"
