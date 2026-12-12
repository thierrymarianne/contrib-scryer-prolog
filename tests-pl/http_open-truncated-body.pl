% The accompanying Rust test starts a server that announces
% Content-Length: 1000 but closes the connection after a few bytes.
% http_open/3 must fail, not abort the process (exit 101).
%
% The outcome is read off ordered clauses under once/1 rather than a
% control construct, so the request is issued exactly once: the server
% accepts a single connection, and a second attempt would not fail for
% the same reason.

:- use_module(library(http/http_open)).

address(Address) :-
    read(address(Address)).

outcome(Address, opened) :-
    http_open(Address, _Stream, []).
outcome(_Address, http_open_failed_cleanly).

main :-
    address(Address),
    once(outcome(Address, Outcome)),
    write(Outcome),
    nl.

:- initialization(main).
