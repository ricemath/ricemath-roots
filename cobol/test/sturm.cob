*> Replays tests/fixtures_sturm/sturm.tsv through the real root count and isolation functions.
*> A count is the fixture count or status 8 (overflow); at least 80 rows must give exact counts.
*> Coefficients are an array of 64-bit integers (COMP-5, 18 digits), constant term first.
identification division.
program-id. sturm.
environment division.
input-output section.
file-control.
    select fixture assign to "tests/fixtures_sturm/sturm.tsv" organization is line sequential.
data division.
file section.
fd  fixture.
01  fixture-line  pic x(1200).
working-storage section.
copy "ricemath-roots-status.cpy".
copy "ricemath-roots-structs.cpy".
01  st            pic s9(9) comp-5.
01  eof-flag      pic x value "N".
01  f-id          pic x(24).
01  f-deg         pic x(8).
01  f-coef        pic x(200).
01  f-count       pic x(8).
01  f-roots       pic x(400).
01  f-ints        pic x(300).
01  f-sep         pic x(8).
01  coef-txt      pic x(24) occurs 31.
01  coef          pic s9(18) comp-5 occurs 31.
01  n             pic 9(18) comp-5.
01  want          pic 9(9).
01  got           pic 9(9) comp-5.
01  cnt           pic 9(18) comp-5.
01  part          pic x(60) occurs 3.
01  p-ends        pic x(50).
01  p-want        pic x(8).
01  p-a           pic x(24).
01  p-b           pic x(24).
01  p-a-num       pic x(24).
01  p-a-den       pic x(24).
01  p-b-num       pic x(24).
01  p-b-den       pic x(24).
01  a-num         pic s9(18) comp-5.
01  a-den         pic s9(18) comp-5.
01  b-num         pic s9(18) comp-5.
01  b-den         pic s9(18) comp-5.
01  root-txt      pic x(40) occurs 31.
01  wrefined.
    05  refined occurs 64.
        10  r-root   comp-2.
        10  r-width  comp-2.
01  expect-root   comp-2.
01  diff          comp-2.
01  tol-max       comp-2.
01  exact         pic 9(6) value 0.
01  fails         pic 9(6) value 0.
01  rows          pic 9(6) value 0.
01  nroots        pic 9(4).
01  i             pic 9(4).
01  j             pic 9(4).
01  one-coef      pic s9(18) comp-5 occurs 2.
procedure division.
    open input fixture
    perform until eof-flag = "Y"
        read fixture at end move "Y" to eof-flag
        not at end
            if fixture-line(1:1) not = "#" and fixture-line(1:2) not = "id"
                perform one-row
            end-if
        end-read
    end-perform
    close fixture
    perform invalid-input
    if exact < 80 display "sturm: only " exact " exact counts" add 1 to fails end-if
    if fails > 0
        display "sturm: " fails " checks failed"
        move 1 to return-code
    else
        display "sturm: all checks passed, " rows " rows, " exact " exact counts"
    end-if
    stop run.

one-row.
    add 1 to rows
    move spaces to f-roots f-ints
    unstring fixture-line delimited by x"09" into f-id f-deg f-coef f-count f-roots f-ints f-sep
    perform varying i from 1 by 1 until i > 31
        move spaces to coef-txt(i)
    end-perform
    move 0 to n
    unstring f-coef delimited by "," into coef-txt(1) coef-txt(2) coef-txt(3) coef-txt(4) coef-txt(5)
        coef-txt(6) coef-txt(7) coef-txt(8) coef-txt(9) coef-txt(10) coef-txt(11) coef-txt(12)
        coef-txt(13) coef-txt(14) coef-txt(15) coef-txt(16) coef-txt(17) coef-txt(18) coef-txt(19)
        coef-txt(20) coef-txt(21) coef-txt(22) coef-txt(23) coef-txt(24) coef-txt(25) coef-txt(26)
        coef-txt(27) coef-txt(28) coef-txt(29) coef-txt(30) coef-txt(31)
        tallying in n
    perform varying i from 1 by 1 until i > n
        compute coef(i) = function numval(coef-txt(i))
    end-perform
    compute want = function numval(f-count)
    *> count of all real roots
    move 0 to got
    call "rm_roots_count_real_roots" using by reference coef(1) by value n
        by reference got by reference rm-error returning st
    if st = rm-roots-ok
        add 1 to exact
        if got not = want display "sturm: " f-id " count " got " want " want add 1 to fails end-if
    else
        if st not = rm-roots-overflow display "sturm: " f-id " status " st add 1 to fails end-if
    end-if
    *> counts in the three intervals
    move spaces to part(1) part(2) part(3)
    unstring f-ints delimited by ";" into part(1) part(2) part(3)
    perform varying j from 1 by 1 until j > 3
        move spaces to p-ends p-want
        unstring part(j) delimited by ":" into p-ends p-want
        unstring p-ends delimited by "," into p-a p-b
        unstring p-a delimited by "/" into p-a-num p-a-den
        unstring p-b delimited by "/" into p-b-num p-b-den
        compute a-num = function numval(p-a-num)
        compute a-den = function numval(p-a-den)
        compute b-num = function numval(p-b-num)
        compute b-den = function numval(p-b-den)
        compute want = function numval(p-want)
        move 0 to got
        call "rm_roots_count_real_roots_in" using by reference coef(1) by value n
            by value a-num by value a-den by value b-num by value b-den
            by reference got by reference rm-error returning st
        if st = rm-roots-ok
            if got not = want display "sturm: " f-id " in " got " want " want add 1 to fails end-if
        else
            if st not = rm-roots-overflow display "sturm: " f-id " in status " st add 1 to fails end-if
        end-if
    end-perform
    *> the roots themselves
    compute want = function numval(f-count)
    move 0 to cnt
    call "rm_roots_real_roots" using by reference coef(1) by value n
        by reference refined(1) by value 64 by reference cnt by reference rm-error returning st
    if st = rm-roots-ok
        if cnt not = want display "sturm: " f-id " roots " cnt add 1 to fails end-if
        if cnt = want and want > 0
            perform varying i from 1 by 1 until i > 31
                move spaces to root-txt(i)
            end-perform
            unstring f-roots delimited by ";" into root-txt(1) root-txt(2) root-txt(3) root-txt(4)
                root-txt(5) root-txt(6) root-txt(7) root-txt(8) root-txt(9) root-txt(10) root-txt(11)
                root-txt(12) root-txt(13) root-txt(14) root-txt(15) root-txt(16) root-txt(17)
                root-txt(18) root-txt(19) root-txt(20) root-txt(21) root-txt(22) root-txt(23)
                root-txt(24) root-txt(25) root-txt(26) root-txt(27) root-txt(28) root-txt(29)
                root-txt(30) root-txt(31)
            perform varying i from 1 by 1 until i > cnt
                compute expect-root = function numval-f(root-txt(i))
                compute diff = function abs(r-root(i) - expect-root)
                compute tol-max = 0.000001 * function max(function abs(expect-root), 1)
                if diff > tol-max display "sturm: " f-id " root " i add 1 to fails end-if
            end-perform
        end-if
    else
        if st not = rm-roots-overflow display "sturm: " f-id " roots status " st add 1 to fails end-if
    end-if.

invalid-input.
    *> an empty coefficient array, a null pointer and a bad interval are rejected with a status
    move 0 to got
    call "rm_roots_count_real_roots" using by reference coef(1) by value 0
        by reference got by reference rm-error returning st
    if st not = rm-roots-invalid-input display "sturm: empty gave " st add 1 to fails end-if
    call "rm_roots_count_real_roots" using by value 0 by value 3
        by reference got by reference rm-error returning st
    if st not = rm-roots-null-pointer display "sturm: null gave " st add 1 to fails end-if
    move 1 to coef(1) move -3 to coef(2) move 1 to coef(3)
    call "rm_roots_count_real_roots_in" using by reference coef(1) by value 3
        by value 0 by value 0 by value 1 by value 1
        by reference got by reference rm-error returning st
    if st not = rm-roots-invalid-input display "sturm: zero denominator gave " st add 1 to fails end-if.
end program sturm.
