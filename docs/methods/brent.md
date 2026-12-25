# Methods of src/brent.rs

## brent

Calculates a root of `f` in the bracket `[a, b]` (unit of `x` is U, unit of `f` is V). It needs `f(a)` and
`f(b)` of opposite sign, or a zero at an end. It keeps three points: `b` the best estimate, `c` the end
with the opposite sign (`|f(b)| <= |f(c)|`), and `a` the previous `b`. This is the state of Brent (1973),
chapter 4, section 2, page 48.

Steps that the code does:

1. `start` checks the ends and the options. A zero at an end, or equal ends, ends the call here.
2. Each pass: if `f(b)` and `f(c)` have the same sign, set `c = a`. If `|f(c)| < |f(b)|`, swap so that `b`
   is the best point.
3. Stop with `Tolerance` when `|c - b| <= xtol + rtol |b|`. Stop with `NoProgress` when `b` and `c` are
   neighbours in the float type. Return `IterationLimit` when `max_iter` passes are done.
4. Choose the next point. `half = (c - b)/2`, `min_step = (xtol + rtol |b|)/2`. The code allows
   interpolation only when: the step before the last is larger than `min_step`; the budget is not reserved
   for bisection (with `xtol > 0`, when the passes left are at most `ceil(log2((hi - lo)/xtol)) + 2`);
   `|f(a)| > |f(b)|`; and the bracket is at most half the width it had at the last interpolation.
5. The interpolation scales `f(a)`, `f(b)`, `f(c)` by the largest magnitude. With `a = c` it is the secant
   step `(c - b) y_b/(y_b - y_c)`. Otherwise it is the Lagrange form of inverse quadratic interpolation:
   `x(0)` from the three points `(y, x)`, taken as a step from `b`. Brent (1973), pages 50-51, writes the same
   interpolation with `r1 = f(a)/f(c)`, `r2 = f(b)/f(c)`, `r3 = f(b)/f(a)` and `p`, `q`.
6. The step `p` is accepted when it is finite, has the sign of `half`, and
   `|p| < min(1.5 |half| - min_step/2, |previous step|/2)`. Otherwise the code bisects: `step = half`.
   Brent's test is `2|p| >= 3|m q|` with `m = (c - b)/2`, and `|p/q| >= |e|/2` for the step before the last
   (pages 50-51); the crate's limit has the same shape but is not the same expression.
7. A step shorter than `min_step` becomes `min_step` toward `c`. If the point equals `b`, it moves one float.
   A point that is not strictly inside the bracket (also after an overflow) becomes the midpoint.
8. Evaluate `f` once. An exact zero stops with `ExactZero`. Then `a = b`, `b = x`.

Differences from Brent (1973): the tolerance is `xtol + rtol |x|` (Brent has `delta = 2 eps |b| + t`, eq.
(2.9), page 51); the crate keeps steps for bisection near the iteration limit (step 4); and the code uses
no `p/q` form.

Valid range and errors: finite ends, `xtol` and `rtol` finite and at least 0, `max_iter` at least 1. Errors:
`InvalidInput`, `NoSignChange`, `NonFiniteValue`, `IterationLimit`.

Source: Brent, R. P. (1973), Algorithms for Minimization Without Derivatives, chapter 4, section 2, pages
48-51, read directly (register: `brent1973`).
