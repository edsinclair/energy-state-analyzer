-module(nesting).
-export([clean_guard_clauses/1, flagged_nested_if/1]).

%% clean — limitation case: Erlang has no else if, and the guard clauses of one if are one level
clean_guard_clauses(X) ->
    if
        X =:= 1 -> one;
        X =:= 2 -> two;
        X =:= 3 -> three;
        X =:= 4 -> four;
        X =:= 5 -> five;
        X =:= 6 -> six;
        X =:= 7 -> seven;
        true -> other
    end.

%% flagged — nesting (medium)
flagged_nested_if(X) ->
    if
        X > 0 ->
            if
                X > 1 ->
                    if
                        X > 2 ->
                            if
                                X > 3 ->
                                    if
                                        X > 4 -> deep;
                                        true -> four
                                    end;
                                true -> three
                            end;
                        true -> two
                    end;
                true -> one
            end;
        true -> none
    end.
