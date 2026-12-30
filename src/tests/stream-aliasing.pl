% NOTE: the tests in this file will need to be changed once
% `open(stream(S1), read, _, NewOptions)` creates a new stream handle `S2` instead of updating
% the options in `S1`. In that case, that specific query will need to be updated
% to instead change the options of `S1`.

alias_dropped_stream :-
    open("README.md", read, S, [alias(readme)]),
    open(stream(S), read, _, [alias(not_readme)]),
    close(S),
    stream_property(readme, file_name(_)). % Should throw an existence_error

realias_user_output :-
    current_output(S),
    open(stream(S), read, _, [alias(not_user_output)]),
    stream_property(S, alias(user_output)). % Should succeed

set_output_alias :-
    set_output(user_error),
    write(user_output, hello). % Should write into stderr, not stdout

set_output_user_output_restores_stdout :-
    open('/tmp/scryer_set_output_test.txt', write, S),
    set_output(S),
    write('TO_FILE'), nl,
    set_output(user_output),
    write('BACK_ON_STDOUT'), nl,
    close(S).

?- set_output_user_output_restores_stdout.
   true.

set_input_user_input_restores_stdin :-
    open('/tmp/scryer_set_input_test.txt', write, W),
    write(W, 'test_data.'), nl(W),
    close(W),
    open('/tmp/scryer_set_input_test.txt', read, R),
    set_input(R),
    current_input(During),
    set_input(user_input),
    current_input(After),
    During \= After,
    close(R).

?- set_input_user_input_restores_stdin.
   true.

close_stdout_after_redirect_protected :-
    current_output(OrigStdout),
    open('/tmp/scryer_close_test.txt', write, S),
    set_output(S),
    catch(close(OrigStdout), _, fail),
    catch(write(OrigStdout, 'STILL_OPEN'), _, fail),
    close(S).

?- close_stdout_after_redirect_protected.
   true.
