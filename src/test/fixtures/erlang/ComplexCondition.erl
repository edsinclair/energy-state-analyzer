%% Complex boolean expressions: one expression that combines too many andalso / orelse
%% operators. The strict and / or are not short-circuiting, so they are not boolean operators
%% and an expression of them reports nothing. This is a limitation of the measure, stated here
%% as a clean case rather than left implicit.
-module(complex_condition).
-export([
    single_operator_chain_over_the_bar/5,
    mixed_operators_over_the_bar/4,
    single_operator_chain_under_the_bar/4,
    mixed_operators_under_the_bar/3,
    parentheses_do_not_split/4,
    nested_callable_counts_separately/5,
    a_long_equality_chain_still_fires/3,
    strict_operators_are_not_boolean/5
]).

%% Positive: four operators of one kind, over the bar of three.
single_operator_chain_over_the_bar(A, B, C, D, E) ->
    A andalso B andalso C andalso D andalso E.

%% Positive: three operators, but a mix, so the weight is four.
mixed_operators_over_the_bar(A, B, C, D) ->
    A andalso B orelse C andalso D.

%% Negative: three operators is not over the bar.
single_operator_chain_under_the_bar(A, B, C, D) ->
    A andalso B andalso C andalso D.

%% Negative: two operators, mixed or not, are under the bar.
mixed_operators_under_the_bar(A, B, C) ->
    A andalso B orelse C.

%% Parentheses continue one expression: the three operators and the mix make one finding.
parentheses_do_not_split(A, B, C, D) ->
    (A andalso B) orelse (C andalso D).

%% The fun holds an expression of its own; the call around it does not join it to anything.
nested_callable_counts_separately(A, B, C, D, E) ->
    Chosen = fun() -> A andalso B andalso C andalso D andalso E end,
    Chosen() andalso B.

%% A field-by-field equality chain is a run of one operator: it fires, but ranks below a mixed
%% expression of the same weight.
a_long_equality_chain_still_fires(A, B, C) ->
    A =:= B andalso B =:= C andalso C =:= A andalso A =/= B andalso B =/= C.

%% Limitation case: and / or are strict, not boolean operators, so this reports nothing.
strict_operators_are_not_boolean(A, B, C, D, E) ->
    A and B and C and D and E.