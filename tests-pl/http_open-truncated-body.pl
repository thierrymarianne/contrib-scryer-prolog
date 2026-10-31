% The accompanying Rust test starts a server that announces
% Content-Length: 1000 but closes the connection after a few bytes.
% http_open/3 must fail, not abort the process (exit 101).

:- use_module(library(http/http_open)).
:- use_module(library(iso_ext)).

address(Address) :-
    read(address(Address)).

main :-
    address(Address),
    (   http_open(Address, _Stream, [])
    ->  write(opened), nl
    ;   write(http_open_failed_cleanly), nl
    ).

:- initialization(main).
