*> Replays the f1, f2 and f3 rows of tests/fixtures/problems.tsv over the C library, through
*> the C trampolines (src/trampoline.c) and COBOL callback programs, for every solver that
*> takes a callback. A row of another family is skipped and counted.
identification division.
program-id. replay.
environment division.
input-output section.
file-control.
    select fixture assign to "tests/fixtures/problems.tsv"
        organization is line sequential.
data division.
file section.
fd  fixture.
01  fixture-line  pic x(1200).
working-storage section.
copy "ricemath-roots-status.cpy".
copy "ricemath-roots-structs.cpy".
01  st            pic s9(9) comp-5.
01  eof-flag      pic x value "N".
01  f-id          pic x(40).
01  f-family      pic x(12).
01  f-params      pic x(40).
01  f-a           pic x(40).
01  f-b           pic x(40).
01  f-x0          pic x(40).
01  f-root        pic x(40).
01  a             comp-2.
01  b             comp-2.
01  x0            comp-2.
01  root          comp-2.
01  diff          comp-2.
01  tol           comp-2 value 1.0e-12.
01  fam-code      pic 9 value 0.
01  fnptr         usage pointer.
01  fnptr-d1      usage pointer.
01  rows-run      pic 9(6) value 0.
01  rows-skipped  pic 9(6) value 0.
01  checks        pic 9(6) value 0.
01  fails         pic 9(6) value 0.
01  solver        pic x(16).
procedure division.
    call "rmc_addr_fn" returning fnptr
    call "rmc_addr_fn_d1" returning fnptr-d1
    open input fixture
    perform until eof-flag = "Y"
        read fixture
            at end move "Y" to eof-flag
            not at end perform one-line
        end-read
    end-perform
    close fixture
    display "replay: rows run " rows-run ", skipped " rows-skipped ", checks " checks
    if fails > 0 or rows-run = 0
        display "replay: " fails " checks failed"
        move 1 to return-code
    else
        display "replay: all checks passed"
    end-if
    stop run.

one-line.
    if fixture-line(1:1) = "#" or fixture-line(1:3) = "id" exit paragraph end-if
    unstring fixture-line delimited by x"09"
        into f-id f-family f-params f-a f-b f-x0 f-root
    end-unstring
    evaluate f-family
        when "f1" move 1 to fam-code
        when "f2" move 2 to fam-code
        when "f3" move 3 to fam-code
        when other
            add 1 to rows-skipped
            exit paragraph
    end-evaluate
    compute a = function numval-f(f-a)
    compute b = function numval-f(f-b)
    compute x0 = function numval-f(f-x0)
    compute root = function numval-f(f-root)
    add 1 to rows-run
    set rm-tramp-entry to entry "poly-fn"
    set rm-tramp-user to address of fam-code
    call "rm_roots_options_default" using by reference rm-options returning st
    perform solve-all.

solve-all.
    move "bisect" to solver
    call "rm_roots_bisect" using by value fnptr by reference rm-tramp-ctx
        by value a by value b by reference rm-options by reference rm-result returning st
    perform check-result
    move "brent" to solver
    call "rm_roots_brent" using by value fnptr by reference rm-tramp-ctx
        by value a by value b by reference rm-options by reference rm-result returning st
    perform check-result
    move "toms748" to solver
    call "rm_roots_toms748" using by value fnptr by reference rm-tramp-ctx
        by value a by value b by reference rm-options by reference rm-result returning st
    perform check-result
    move "chandrupatla" to solver
    call "rm_roots_chandrupatla" using by value fnptr by reference rm-tramp-ctx
        by value a by value b by reference rm-options by reference rm-result returning st
    perform check-result
    move "itp" to solver
    call "rm_roots_itp" using by value fnptr by reference rm-tramp-ctx
        by value a by value b by reference rm-options by reference rm-result returning st
    perform check-result
    move "ridders" to solver
    call "rm_roots_ridders" using by value fnptr by reference rm-tramp-ctx
        by value a by value b by reference rm-options by reference rm-result returning st
    perform check-result
    set rm-tramp-entry to entry "poly-fn-d1"
    move "newton" to solver
    call "rm_roots_newton" using by value fnptr-d1 by reference rm-tramp-ctx
        by value a by value b by value x0 by reference rm-options
        by reference rm-result returning st
    perform check-result.

check-result.
    add 1 to checks
    if st not = rm-roots-ok
        display "replay: " solver " " f-id " status " st
        add 1 to fails
    else
        compute diff = function abs(rm-res-root - root)
        if diff > tol
            display "replay: " solver " " f-id " root differs by " diff
            add 1 to fails
        end-if
    end-if.
end program replay.

*> Callback for the solvers that take f(x): called by rmc_fn with x, the user pointer, value.
identification division.
program-id. poly-fn.
data division.
linkage section.
01  lx            comp-2.
01  lfam          pic 9.
01  lval          comp-2.
procedure division using lx lfam lval.
    evaluate lfam
        when 1 compute lval = lx * (lx - 1)
        when 2 compute lval = lx * lx - 1
        when other compute lval = lx * (lx - 1) * (lx - 2) * (lx - 3)
    end-evaluate
    goback.
end program poly-fn.

*> Callback for newton: value and first derivative.
identification division.
program-id. poly-fn-d1.
data division.
linkage section.
01  lx            comp-2.
01  lfam          pic 9.
01  lval          comp-2.
01  ld1           comp-2.
procedure division using lx lfam lval ld1.
    evaluate lfam
        when 1
            compute lval = lx * (lx - 1)
            compute ld1 = 2 * lx - 1
        when 2
            compute lval = lx * lx - 1
            compute ld1 = 2 * lx
        when other
            compute lval = lx * (lx - 1) * (lx - 2) * (lx - 3)
            compute ld1 = 4 * lx * lx * lx - 18 * lx * lx + 22 * lx - 6
    end-evaluate
    goback.
end program poly-fn-d1.
