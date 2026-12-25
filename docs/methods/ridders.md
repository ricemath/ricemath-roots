# Methods of src/ridders.rs

## ridders

Calculates a root in a bracket by exponential interpolation. Units: `x` in U, `f` in V; the scaled values
`u`, `v`, `w` have the unit V and the correction has the unit U.

Derivation: let `lo < hi`, `m = (lo + hi)/2`, `h = m - lo`, and `v = f(lo)`, `u = f(m)`, `w = f(hi)` with
`v w < 0` (a sign change). Multiply `f` by an exponential factor, `g(x) = f(x) Q^(x - lo)` with `Q > 0`; `g` has
the same roots as `f`. Put `R = Q^h`. The values of `g` at the three equally spaced points are
`v`, `u R` and `w R^2`. Choose `R` so that they lie on a line: the middle value is the mean of the other two,
`2 u R = v + w R^2`, that is `w R^2 - 2 u R + v = 0`. Then `R = (u +- den)/w` with `den = sqrt(u^2 - v w)`.
Because `v w < 0`, `den^2 > u^2`, `den > |u|`, and the product of the two roots `v/w` is negative, so exactly
one root is positive. It is `R = (u + den)/w` for `w > 0` and `R = (u - den)/w` for `w < 0`. The false position
step uses the line through `(lo, v)` and `(m, u R)`; its zero is `x = lo - h v/(u R - v)`.

For `w > 0` (then `v < 0`, so `f(lo) < f(hi)`): `u R - v = (u^2 + u den - v w)/w = den (den + u)/w`, because
`u^2 - v w = den^2`. So `x - m = -h - h v w/(den (den + u)) = -h (den (den + u) + v w)/(den (den + u))`.
With `v w = u^2 - den^2` the numerator is `den^2 + u den + u^2 - den^2 = u (den + u)`, hence `x = m - h u/den`.
For `w < 0` (then `v > 0`, so `f(lo) > f(hi)`): `u R - v = den (den - u)/w`, and the same steps give
`x - m = h u/den`. So `x = m + s h u/den`, with `s = +1` when `f(lo) > f(hi)` and `s = -1` otherwise. A common
scale factor of `u`, `v`, `w` cancels in `u/den`, which is why the code may scale the three values. The line
through `g` has the root `x`; because `Q^(x - lo) > 0`, `f(x)` is small when `f` is close to an exponential
times a line. The method uses this as a candidate only; the bracket is kept by the sign test below.

Steps that the code does:

1. `start` checks ends and options.
2. Each pass: stop with `Tolerance`, `NoProgress` (midpoint not strictly inside), or `IterationLimit`.
3. Evaluate `f(m)` at the midpoint `m`. An exact zero stops with `ExactZero`.
4. Correction: with the scaled values `u = f(m)`, `v = f(lo)`, `w = f(hi)`: `den = sqrt(u^2 - v w)` and the
   candidate `m + (m - lo) s u/den` with `s = +1` when `f(lo) > f(hi)`, else `-1`.
5. Keep the half of the bracket that has the sign change (this progress is made even if the candidate is
   unusable). When `den = 0` or the candidate is not strictly inside the new bracket, go to the next pass.
   Otherwise evaluate `f` at the candidate, stop on an exact zero, and keep the half with the sign change.

Each pass uses one or two evaluations. Valid range and errors: as `start`; `InvalidInput`, `NoSignChange`,
`NonFiniteValue`, `IterationLimit`.

Source: the derivation above is complete from the stated starting facts; Ridders (1979) is the historical name
(the paper was not read; the spec took it from the references of scipy.optimize.ridder).
