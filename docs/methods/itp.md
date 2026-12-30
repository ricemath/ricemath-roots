# Methods of src/itp.rs

## itp

Calculates a root in a bracket `[lo, hi]` with the steps interpolate, truncate, project. The code does:

1. `start` checks ends and options. `epsilon = max(xtol/2, tiny)`; with `xtol = 0` it is
   `eps max(|lo|, |hi|)/2`. A budget `B` is built as `epsilon 2^(n_half + n0)` by doubling from `epsilon`
   until it passes the initial half width, then one more doubling; `B` halves after each pass.
2. Each pass: stop with `Tolerance` (`hi - lo <= xtol + rtol |x|`), `NoProgress`, or `IterationLimit`.
3. Interpolate: with `left = |f(lo)|`, `right = |f(hi)|` (scaled), the secant point
   `lo (1 - s) + hi s` with `s = left/(left + right)`.
4. Truncate: move from the secant point toward the midpoint `m` by `min(delta, |m - secant|)`, with
   `delta = 0.4 w^2/w0` (`w` half width now, `w0` at the start).
5. Project: keep the point within `max(B - w, 0)` of `m`. Then keep it strictly inside `(lo, hi)`.
6. Evaluate once; an exact zero stops with `ExactZero`; keep the half with the sign change.

Source: Oliveira and Takahashi (2020). The paper was not read; the function is in the gap list. The
constant 0.4 is the code's choice, with no source read.
