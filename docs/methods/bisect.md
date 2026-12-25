# Methods of src/bisect.rs

## bisect

Definition: bisection finds `x` in the bracket `[lo, hi]` with `f(lo)` and `f(hi)` of opposite sign by
replacing the bracket with the half of it that still has a sign change. With `m = (lo + hi)/2`: if `f(m)`
has the sign of `f(lo)` the new bracket is `[m, hi]`, otherwise `[lo, m]`. The width after `n` passes is
`(hi - lo)/2^n`. Units: `x` in U, `f` in V.

Steps that the code does:

1. `start` checks the ends and the options. A zero at an end ends the call.
2. Each pass: the result `x` is the end with the smaller `|f|`. Stop with `Tolerance` when
   `hi - lo <= xtol + rtol |x|`. Stop with `NoProgress` when the midpoint is not strictly inside the
   bracket (neighbouring floats). Return `IterationLimit` when `max_iter` passes are done.
3. Evaluate `f(m)` once (a midpoint that does not overflow). An exact zero stops with `ExactZero`.
   Otherwise keep the half with the sign change.

Valid range and errors: finite ends in any order, `xtol` and `rtol` finite and at least 0, `max_iter` at
least 1. Errors: `InvalidInput`, `NoSignChange`, `NonFiniteValue`, `IterationLimit`.

Source: none needed; the method is the definition above.
