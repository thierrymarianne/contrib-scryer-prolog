:- use_module(library(format)).

/* A module-qualified goal written in a clause body must resolve to the
   predicate that exists when the goal RUNS, not to whatever existed when
   the clause was compiled.

   greeting/1 is undefined while late_call/0 is being compiled, and is
   defined only once run/0 asserts it. A call site bound to a private,
   never-inserted index at compile time stays undefined forever and raises
   an existence_error here; one bound to user's canonical index sees the
   definition.

   Meta-calls were never affected -- call/1 and catch/3 resolve afresh --
   so the regression this pins down was invisible to any test that wrapped
   the goal.
*/

late_call :-
    user:greeting(Greeting),
    format("~q~n", [Greeting]).

run :-
    assertz(user:greeting(hello)),
    late_call,
    halt(0).

:- initialization(run).
