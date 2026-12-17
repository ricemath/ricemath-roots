*> Calls of the functions that need no callback, and the rejected input of the solvers.
identification division.
program-id. api.
data division.
working-storage section.
copy "ricemath-roots-status.cpy".
copy "ricemath-roots-structs.cpy".
01  st            pic s9(9) comp-5.
01  p             usage pointer.
01  a             comp-2 value 1.0.
01  b             comp-2 value 2.0.
01  x0            comp-2 value 1.5.
01  af            comp-1 value 1.0.
01  bf            comp-1 value 2.0.
01  x0f           comp-1 value 1.5.
01  code-in       pic s9(9) comp-5.
01  fails         pic 9(4) value 0.
linkage section.
01  text-view     pic x(32).
procedure division.
    *> options default, f64
    call "rm_roots_options_default" using by reference rm-options returning st
    perform check-ok
    if rm-opt-max-iter = 0 or rm-opt-xtol < 0 or rm-opt-rtol < 0 perform fail-it end-if
    *> options default, f32
    call "rm_roots_options_default_f32" using by reference rm-options-f32 returning st
    perform check-ok
    if rm-opt-max-iter-f32 = 0 perform fail-it end-if
    *> a null output is rejected with a status
    call "rm_roots_options_default" using by value 0 returning st
    perform check-null
    call "rm_roots_options_default_f32" using by value 0 returning st
    perform check-null
    *> version string
    call "rm_roots_version" returning p
    if p = null perform fail-it end-if
    set address of text-view to p
    if text-view(1:1) = space or text-view(1:1) = low-value perform fail-it end-if
    *> status names
    perform varying code-in from 0 by 1 until code-in > 7
        call "rm_roots_status_name" using by value code-in returning p
        if p = null perform fail-it end-if
        set address of text-view to p
        if text-view(1:1) = space or text-view(1:1) = low-value perform fail-it end-if
    end-perform
    call "rm_roots_status_name" using by value 99 returning p
    set address of text-view to p
    if text-view(1:7) not = "unknown" perform fail-it end-if
    *> a null callback gives status 5 and the process goes on (f64)
    call "rm_roots_bisect" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_brent" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_toms748" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_chandrupatla" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_itp" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_ridders" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_newton" using by value 0 by value 0 by value a by value b by value x0
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_halley" using by value 0 by value 0 by value a by value b by value x0
        by reference rm-options by reference rm-result returning st
    perform check-null
    call "rm_roots_expand_bracket" using by value 0 by value 0 by value a by value b
        by value a by value 10 by reference rm-bracket returning st
    perform check-null
    *> the same for f32
    call "rm_roots_bisect_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_brent_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_toms748_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_chandrupatla_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_itp_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_ridders_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_newton_f32" using by value 0 by value 0 by value af by value bf by value x0f
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_halley_f32" using by value 0 by value 0 by value af by value bf by value x0f
        by reference rm-options-f32 by reference rm-result-f32 returning st
    perform check-null
    call "rm_roots_expand_bracket_f32" using by value 0 by value 0 by value af by value bf
        by value af by value 10 by reference rm-bracket-f32 returning st
    perform check-null
    *> detail functions: a null callback fills the detail with status 5
    call "rm_roots_brent_detail" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    if rm-err-status not = rm-roots-null-pointer perform fail-it end-if
    call "rm_roots_brent_detail_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 by reference rm-error-f32
        returning st
    perform check-null
    if rm-err-status-f32 not = rm-roots-null-pointer perform fail-it end-if
    call "rm_roots_bisect_detail" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_toms748_detail" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_chandrupatla_detail" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_itp_detail" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_ridders_detail" using by value 0 by value 0 by value a by value b
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_newton_detail" using by value 0 by value 0 by value a by value b by value x0
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_halley_detail" using by value 0 by value 0 by value a by value b by value x0
        by reference rm-options by reference rm-result by reference rm-error returning st
    perform check-null
    call "rm_roots_expand_bracket_detail" using by value 0 by value 0 by value a by value b
        by value a by value 10 by reference rm-bracket by reference rm-error returning st
    perform check-null
    call "rm_roots_bisect_detail_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 by reference rm-error-f32
        returning st
    perform check-null
    call "rm_roots_toms748_detail_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 by reference rm-error-f32
        returning st
    perform check-null
    call "rm_roots_chandrupatla_detail_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 by reference rm-error-f32
        returning st
    perform check-null
    call "rm_roots_itp_detail_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 by reference rm-error-f32
        returning st
    perform check-null
    call "rm_roots_ridders_detail_f32" using by value 0 by value 0 by value af by value bf
        by reference rm-options-f32 by reference rm-result-f32 by reference rm-error-f32
        returning st
    perform check-null
    call "rm_roots_newton_detail_f32" using by value 0 by value 0 by value af by value bf
        by value x0f by reference rm-options-f32 by reference rm-result-f32
        by reference rm-error-f32 returning st
    perform check-null
    call "rm_roots_halley_detail_f32" using by value 0 by value 0 by value af by value bf
        by value x0f by reference rm-options-f32 by reference rm-result-f32
        by reference rm-error-f32 returning st
    perform check-null
    call "rm_roots_expand_bracket_detail_f32" using by value 0 by value 0 by value af by value bf
        by value af by value 10 by reference rm-bracket-f32 by reference rm-error-f32
        returning st
    perform check-null
    if fails > 0
        display "api: " fails " checks failed"
        move 1 to return-code
    else
        display "api: all checks passed"
    end-if
    stop run.

check-ok.
    if st not = rm-roots-ok perform fail-it end-if.

check-null.
    if st not = rm-roots-null-pointer perform fail-it end-if.

fail-it.
    add 1 to fails
    display "api: check failed, status " st.
end program api.
