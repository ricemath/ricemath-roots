# Methods of src/bisect.rs

## bisect

Bisection finds `x` in the bracket `[lo, hi]` with `f(lo)` and `f(hi)` of opposite sign by replacing the
bracket with the half of it that still has a sign change. With `m = (lo + hi)/2`: if `f(m)` has the sign of
`f(lo)` the new bracket is `[m, hi]`, otherwise `[lo, m]`. The width after `n` passes is `(hi - lo)/2^n`.
Units: `x` in U, `f` in V.

Derivation: let `f` be continuous on `[lo, hi]` with `f(lo) f(hi) < 0`. By the intermediate value theorem
there is a root in `(lo, hi)`. Let `m` be the midpoint. If `f(m) = 0` the root is found. Otherwise `f(m)` has
the sign of exactly one of `f(lo)` and `f(hi)`, because these two have opposite signs. If it has the sign of
`f(lo)`, then `f(m) f(hi) < 0` and the half `[m, hi]` has a sign change; if not, `f(lo) f(m) < 0` and the half
`[lo, m]` has one. In each case the intermediate value theorem puts a root in the new bracket, so the
property "a sign change" holds again. Each pass halves the width, so after `n` passes the width is
`(hi - lo)/2^n`, which is below any positive tolerance for large `n`; every point of the bracket is within the
width of a root. In floating point the midpoint is computed without overflow, and when it is not strictly
inside the bracket the two ends are neighbouring floats and the run stops with `NoProgress`.

Steps that the code does:

1. `start` checks the ends and the options. A zero at an end ends the call.
2. Each pass: the result `x` is the end with the smaller `|f|`. Stop with `Tolerance` when
   `hi - lo <= xtol + rtol |x|`. Stop with `NoProgress` when the midpoint is not strictly inside the
   bracket (neighbouring floats). Return `IterationLimit` when `max_iter` passes are done.
3. Evaluate `f(m)` once (a midpoint that does not overflow). An exact zero stops with `ExactZero`.
   Otherwise keep the half with the sign change.

Valid range and errors: finite ends in any order, `xtol` and `rtol` finite and at least 0, `max_iter` at
least 1. Errors: `InvalidInput`, `NoSignChange`, `NonFiniteValue`, `IterationLimit`.

Source: none needed; the method is derived above.
