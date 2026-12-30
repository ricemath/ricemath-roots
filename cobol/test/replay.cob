*> Replays the f1 and f2 rows of tests/fixtures/problems.tsv through the C trampolines
*> (src/trampoline.c) and COBOL callbacks, for the bracketing solvers and newton.
identification division.
program-id. replay.
environment division.
input-output section.
file-control.
    select fixture assign to "tests/fixtures/problems.tsv" organization is line sequential.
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
01  fam-code      pic 9 value 0.
01  fnptr         usage pointer.
01  fnptr-d1      usage pointer.
01  rows-run      pic 9(6) value 0.
01  checks        pic 9(6) value 0.
01  fails         pic 9(6) value 0.
01  solver        pic x(24).
01  k             pic 9.
01  name-list.
    05  filler pic x(24) value "rm_roots_bisect".
    05  filler pic x(24) value "rm_roots_brent".
    05  filler pic x(24) value "rm_roots_toms748".
    05  filler pic x(24) value "rm_roots_chandrupatla".
    05  filler pic x(24) value "rm_roots_itp".
    05  filler pic x(24) value "rm_roots_ridders".
    05  filler pic x(24) value "rm_roots_newton".
01  names redefines name-list pic x(24) occurs 7.
procedure division.
    call "rmc_addr_fn" returning fnptr
    call "rmc_addr_fn_d1" returning fnptr-d1
    open input fixture
    perform until eof-flag = "Y"
        read fixture at end move "Y" to eof-flag not at end perform one-line end-read
    end-perform
    close fixture
    display "replay: rows run " rows-run ", checks " checks
    if fails > 0 or rows-run = 0
        display "replay: " fails " checks failed"
        move 1 to return-code
    else
        display "replay: all checks passed"
    end-if
    stop run.

one-line.
    if fixture-line(1:1) = "#" or fixture-line(1:2) = "id" exit paragraph end-if
    unstring fixture-line delimited by x"09" into f-id f-family f-params f-a f-b f-x0 f-root
    evaluate f-family
        when "f1" move 1 to fam-code
        when "f2" move 2 to fam-code
        when other exit paragraph
    end-evaluate
    compute a = function numval-f(f-a)
    compute b = function numval-f(f-b)
    compute x0 = function numval-f(f-x0)
    compute root = function numval-f(f-root)
    add 1 to rows-run
    set rm-tramp-user to address of fam-code
    call "rm_roots_options_default" using by reference rm-options returning st
    perform varying k from 1 by 1 until k > 7
        move names(k) to solver
        if k = 7
            set rm-tramp-entry to entry "poly-fn-d1"
            call solver using by value fnptr-d1 by reference rm-tramp-ctx
                by value a by value b by value x0 by reference rm-options
                by reference rm-result returning st
        else
            set rm-tramp-entry to entry "poly-fn"
            call solver using by value fnptr by reference rm-tramp-ctx
                by value a by value b by reference rm-options by reference rm-result returning st
        end-if
        perform check-result
    end-perform.

check-result.
    add 1 to checks
    compute diff = function abs(rm-res-root - root)
    if st not = rm-roots-ok or diff > 1.0e-12
        display "replay: " solver " " f-id " status " st " diff " diff
        add 1 to fails
    end-if.
end program replay.

identification division.
program-id. poly-fn.
data division.
linkage section.
01  lx            comp-2.
01  lfam          pic 9.
01  lval          comp-2.
procedure division using lx lfam lval.
    if lfam = 1 compute lval = lx * (lx - 1) else compute lval = lx * lx - 1 end-if
    goback.
end program poly-fn.

identification division.
program-id. poly-fn-d1.
data division.
linkage section.
01  lx            comp-2.
01  lfam          pic 9.
01  lval          comp-2.
01  ld1           comp-2.
procedure division using lx lfam lval ld1.
    if lfam = 1
        compute lval = lx * (lx - 1)
        compute ld1 = 2 * lx - 1
    else
        compute lval = lx * lx - 1
        compute ld1 = 2 * lx
    end-if
    goback.
end program poly-fn-d1.
