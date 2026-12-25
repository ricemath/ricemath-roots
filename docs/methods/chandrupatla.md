# Methods of src/chandrupatla.rs

## chandrupatla

Calculates a root in a bracket. It keeps `a` (newest point), `b` (the end with the opposite sign) and `c`
(the end that was dropped before). The code does:

1. `start` checks ends and options (a zero at an end ends the call).
2. Each pass: `x` is the point of `a`, `b` with the smaller `|f|`. Stop with `Tolerance`
   (`|b - a| <= xtol + rtol |x|`), `NoProgress` (neighbouring floats), or return `IterationLimit`.
3. Next point: `t = 1/2` (bisection). With the scaled ordinates `y`, compute `xi = (a - b)/(c - b)` and
   `phi = (y_a - y_b)/(y_c - y_b)`. When `0 < xi < 1` and `1 - sqrt(1 - xi) < phi < sqrt(xi)`, the inverse
   quadratic value `t = y_a/(y_a - y_b) y_c/(y_c - y_b) + (c - a)/(b - a) y_a/(y_a - y_c) y_b/(y_b - y_c)` is
   used when it is finite and inside `(0, 1)`.
4. `t` is kept at least `tolerance(x)/(2 (hi - lo))` away from both ends. The point is `a + t (b - a)`
   (the midpoint for `t = 1/2`) and is moved inside the open bracket if rounding put it on an end.
5. Evaluate once. An exact zero stops with `ExactZero`. Otherwise the new point replaces `a`; when it has
   the sign opposite to the old `a`, the old `a` becomes `b` and the old `b` becomes `c`; else the old `a`
   becomes `c`.

Source: Chandrupatla (1997). The paper was not read; the register says so and the function is in the gap
list.
