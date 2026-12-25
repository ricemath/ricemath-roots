*> Replays tests/fixtures_polynomial/polynomial_roots.tsv through the polynomial functions of the
*> C library with the tolerance of the Rust test, then checks invalid input and single precision.
identification division.
program-id. polynomial.
environment division.
input-output section.
file-control.
    select fixture assign to "tests/fixtures_polynomial/polynomial_roots.tsv"
        organization is line sequential.
data division.
file section.
fd  fixture.
01  fixture-line  pic x(12000).
working-storage section.
copy "ricemath-roots-status.cpy".
copy "ricemath-roots-structs.cpy".
01  st            pic s9(9) comp-5.
01  eof-flag      pic x value "N".
01  f-id          pic x(40).
01  f-note        pic x(80).
01  f-n           pic x(10).
01  f-coef        pic x(3000).
01  f-roots       pic x(12000).
01  f-kappa       pic x(3000).
01  f-mult        pic x(200).
01  tok           pic x(120).
01  pair          pic x(300).
01  short-tok     pic x(60).
01  mant          pic x(120).
01  expo          pic x(20).
01  ptr           pic 9(6).
01  ptr2          pic 9(6).
01  cnt           pic 9(4).
01  nroots        pic 9(4).
01  j             pic 9(4).
01  best          pic 9(4).
01  kk            pic 9(4).
01  coefs         comp-2 occurs 101.
01  re            comp-2 occurs 100.
01  im            comp-2 occurs 100.
01  errs          comp-2 occurs 100.
01  work          comp-2 occurs 1000.
01  want-re       comp-2 occurs 100.
01  want-im       comp-2 occurs 100.
01  kappa         comp-2 occurs 100.
01  mult          comp-2 occurs 100.
01  used          pic 9 occurs 100.
01  work-len      usage binary-double unsigned.
01  count-u       usage binary-double unsigned.
01  max-iter      pic 9(9) comp-5 value 100.
01  null-ptr      usage pointer value null.
01  sweeps        pic 9(9) comp-5.
01  d             comp-2.
01  bestd         comp-2.
01  tol           comp-2.
01  eps           comp-2 value 2.220446049250313e-16.
01  size-z        comp-2.
01  nn            comp-2.
01  rows-run      pic 9(6) value 0.
01  checks        pic 9(6) value 0.
01  fails         pic 9(6) value 0.
01  ca            comp-2.
01  cb            comp-2.
01  cc            comp-2.
01  fa            comp-1.
01  fb            comp-1.
01  fc            comp-1.
01  fre           comp-1 occurs 3.
01  fim           comp-1 occurs 3.
01  fwork         comp-1 occurs 100.
01  fcoef         comp-1 occurs 3.
01  ferrs         comp-1 occurs 3.
01  fdiff         comp-2.
procedure division.
    open input fixture
    perform until eof-flag = "Y"
        read fixture at end move "Y" to eof-flag not at end perform one-line end-read
    end-perform
    close fixture
    perform invalid-input
    perform single-precision
    perform work-length
    display "polynomial: rows run " rows-run ", checks " checks
    if fails > 0 or rows-run = 0
        display "polynomial: " fails " checks failed"
        move 1 to return-code
    else
        display "polynomial: all checks passed"
    end-if
    stop run.

one-line.
    if fixture-line(1:1) = "#" or fixture-line(1:2) = "id" exit paragraph end-if
    unstring fixture-line delimited by x"09"
        into f-id f-note f-n f-coef f-roots f-kappa f-mult
    perform parse-row
    if cnt > 101 exit paragraph end-if
    add 1 to rows-run
    *> polynomial_roots
    move cnt to count-u
    call "rm_roots_polynomial_work_len" using by value nroots returning work-len
    call "rm_roots_polynomial" using by reference coefs(1) by value count-u
        by reference re(1) by reference im(1) by reference work(1) by value work-len
        by value max-iter by reference sweeps by reference rm-error returning st
    perform check-ok
    perform match-roots
    *> polynomial_root_errors
    call "rm_roots_polynomial_errors" using by reference coefs(1) by value count-u
        by reference re(1) by reference im(1) by reference errs(1)
        by reference rm-error returning st
    perform check-ok
    perform varying j from 1 by 1 until j > nroots
        add 1 to checks
        if errs(j) < 0 or errs(j) not = errs(j) add 1 to fails display "polynomial: bad bound " f-id end-if
    end-perform
    *> quadratic_roots and cubic_roots
    if cnt = 3
        call "rm_roots_quadratic" using by value coefs(3) by value coefs(2) by value coefs(1)
            by reference re(1) by reference im(1) by reference rm-error returning st
        perform check-ok
        perform match-roots
    end-if
    if cnt = 4
        call "rm_roots_cubic" using by value coefs(4) by value coefs(3) by value coefs(2)
            by value coefs(1) by reference re(1) by reference im(1) by reference rm-error returning st
        perform check-ok
        perform match-roots
    end-if.

*> Keep 20 digits of the mantissa: NUMVAL-F reads at most 38 digits, the tokens have up to 60.
shorten.
    move spaces to mant expo short-tok
    unstring tok delimited by "e" into mant expo
    if expo = spaces
        move mant(1:20) to short-tok
    else
        string mant(1:20) delimited by space "e" delimited by size expo delimited by space
            into short-tok
    end-if.

parse-row.
    move 0 to cnt
    move 1 to ptr
    perform until ptr > length of f-coef or f-coef(ptr:1) = space
        move spaces to tok
        unstring f-coef delimited by "," into tok with pointer ptr
        add 1 to cnt
        perform shorten
        compute coefs(cnt) = function numval-f(short-tok)
    end-perform
    compute nroots = cnt - 1
    move 0 to kk
    move 1 to ptr
    perform until ptr > length of f-roots or f-roots(ptr:1) = space
        move spaces to pair
        unstring f-roots delimited by ";" into pair with pointer ptr
        add 1 to kk
        move 1 to ptr2
        move spaces to tok
        unstring pair delimited by ":" into tok with pointer ptr2
        perform shorten
        compute want-re(kk) = function numval-f(short-tok)
        move spaces to tok
        unstring pair delimited by ":" into tok with pointer ptr2
        perform shorten
        compute want-im(kk) = function numval-f(short-tok)
    end-perform
    move 0 to kk
    move 1 to ptr
    perform until ptr > length of f-kappa or f-kappa(ptr:1) = space
        move spaces to tok
        unstring f-kappa delimited by ";" into tok with pointer ptr
        add 1 to kk
        perform shorten
        compute kappa(kk) = function numval-f(short-tok)
    end-perform
    move 0 to kk
    move 1 to ptr
    perform until ptr > length of f-mult or f-mult(ptr:1) = space
        move spaces to tok
        unstring f-mult delimited by ";" into tok with pointer ptr
        add 1 to kk
        perform shorten
        compute mult(kk) = function numval-f(short-tok)
    end-perform.

*> Each wanted root takes the nearest unused computed root, within 16 (4 n eps kappa)^(1/m) + 4 eps |z|.
match-roots.
    perform varying j from 1 by 1 until j > nroots move 0 to used(j) end-perform
    perform varying kk from 1 by 1 until kk > nroots
        move 0 to best
        move 1.0e300 to bestd
        perform varying j from 1 by 1 until j > nroots
            if used(j) = 0
                compute d = function sqrt((re(j) - want-re(kk)) ** 2 + (im(j) - want-im(kk)) ** 2)
                if d < bestd move d to bestd move j to best end-if
            end-if
        end-perform
        add 1 to checks
        if best = 0
            add 1 to fails
        else
            move 1 to used(best)
            compute nn = nroots
            compute size-z = function sqrt(want-re(kk) ** 2 + want-im(kk) ** 2)
            compute tol = 16 * (4 * nn * eps * kappa(kk)) ** (1 / mult(kk)) + 4 * eps * size-z
            if bestd > tol
                add 1 to fails
                display "polynomial: " f-id " root " kk " distance " bestd " tolerance " tol
            end-if
        end-if
    end-perform.

*> Invalid input: a zero leading coefficient gives status 3 and a reason; a null output gives status 5.
invalid-input.
    move 0 to ca
    move 1 to cb
    move 1 to cc
    call "rm_roots_quadratic" using by value ca by value cb by value cc
        by reference re(1) by reference im(1) by reference rm-error returning st
    add 1 to checks
    if st not = rm-roots-invalid-input or rm-err-reason(1:1) = space or rm-err-reason(1:1) = low-value
        add 1 to fails display "polynomial: invalid input not reported, status " st
    end-if
    move 1 to coefs(1)
    move 1 to coefs(2)
    move 1 to coefs(3)
    move 3 to count-u
    call "rm_roots_polynomial" using by reference coefs(1) by value count-u
        by value null-ptr by reference im(1) by reference work(1) by value 100
        by value max-iter by value null-ptr by value null-ptr returning st
    add 1 to checks
    if st not = rm-roots-null-pointer add 1 to fails display "polynomial: null output status " st end-if.

*> x^2 - 2 in single precision, through the quadratic, polynomial and error functions.
single-precision.
    move 1 to fa
    move 0 to fb
    compute fc = -2
    call "rm_roots_quadratic_f32" using by value fa by value fb by value fc
        by reference fre(1) by reference fim(1) by reference rm-error-f32 returning st
    perform check-ok
    compute fdiff = function abs(function abs(fre(1)) - 1.4142135)
    add 1 to checks
    if fdiff > 1.0e-6 add 1 to fails display "polynomial: f32 quadratic " fre(1) end-if
    move fc to fcoef(1)
    move fb to fcoef(2)
    move fa to fcoef(3)
    move 3 to count-u
    call "rm_roots_polynomial_f32" using by reference fcoef(1) by value count-u
        by reference fre(1) by reference fim(1) by reference fwork(1) by value 100
        by value max-iter by reference sweeps by reference rm-error-f32 returning st
    perform check-ok
    compute fdiff = function abs(function abs(fre(1)) - 1.4142135)
    add 1 to checks
    if fdiff > 1.0e-6 add 1 to fails display "polynomial: f32 polynomial " fre(1) end-if
    call "rm_roots_polynomial_errors_f32" using by reference fcoef(1) by value count-u
        by reference fre(1) by reference fim(1) by reference ferrs(1)
        by reference rm-error-f32 returning st
    perform check-ok.

work-length.
    call "rm_roots_polynomial_work_len" using by value 4 returning work-len
    add 1 to checks
    if work-len not = 15 add 1 to fails display "polynomial: work length " work-len end-if.

check-ok.
    add 1 to checks
    if st not = rm-roots-ok
        add 1 to fails
        display "polynomial: " f-id " status " st
    end-if.
end program polynomial.
