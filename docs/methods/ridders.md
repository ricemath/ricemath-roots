# Methods of src/ridders.rs

## ridders

Calculates a root in a bracket by exponential interpolation. The code does:

1. `start` checks ends and options.
2. Each pass: stop with `Tolerance`, `NoProgress` (midpoint not strictly inside), or `IterationLimit`.
3. Evaluate `f(m)` at the midpoint `m`. An exact zero stops with `ExactZero`.
4. Correction: with the scaled values `u = f(m)`, `v = f(lo)`, `w = f(hi)`: `den = sqrt(u^2 - v w)` and the
   candidate `m + (m - lo) s u/den` with `s = +1` when `f(lo) > f(hi)`, else `-1`.
5. Keep the half of the bracket that has the sign change (this progress is made even if the candidate is
   unusable). When `den = 0` or the candidate is not strictly inside the new bracket, go to the next pass.
   Otherwise evaluate `f` at the candidate, stop on an exact zero, and keep the half with the sign change.

Each pass uses one or two evaluations. Source: Ridders (1979). The paper was not read; the function is in
the gap list.
