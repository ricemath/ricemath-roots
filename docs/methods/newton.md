# Methods of src/newton.rs

Both functions call one routine. The routine keeps a bracket `[lo, hi]` from `start`, so the start point
`x0` must be finite and inside the ends or `InvalidInput`.

Steps that the code does in each pass:

1. Stop with `Tolerance` when `hi - lo <= xtol + rtol |x|` for the end `x` of smaller `|f|`; `NoProgress`
   when the midpoint is not strictly inside; `IterationLimit` when `max_iter` is used.
2. The candidate is replaced by the midpoint when it is not finite, when it is outside the open bracket
   (after the first pass), or when, from the third pass on, the bracket did not halve over two passes.
3. Evaluate `f`, `f'` (and `f''` for Halley) at the candidate in one call. An exact zero stops with
   `ExactZero`. The candidate then replaces the end with the same sign of `f`.
4. The next candidate comes from the step formula below. It is NaN when `f'` is 0 or a derivative is not
   finite, and the next pass then bisects.

## newton

Calculates a root of `f` from `f` and `f'` (units: `x` in U, `f` in V, `f'` in V/U).

Derivation: start from the first-order Taylor model `f(x + h) = f(x) + f'(x) h` and set it to 0. Then
`h = -f(x)/f'(x)` and the next point is `x - f(x)/f'(x)`. The code calls the routine with `f'' = 0`, so its
correction factor is 1 and the step is this one.

## halley

Calculates a root of `f` from `f`, `f'` and `f''` (`f''` in V/U^2).

Derivation: start from the second-order model `0 = f + f' h + f'' h^2/2`. Write it as
`0 = f + h (f' + f'' h/2)`, so `h = -f/(f' + f'' h/2)`. Put the Newton step `h = -f/f'` into the `h` on the
right: `h = -f/(f' - f f''/(2 f'))`. Divide by `f'`: `h = -(f/f')/(1 - (f/f')(f''/f')/2)`. The code computes
`step = f/f'`, `correction = 1 - (step/2)(f''/f')`, and the next point `x - step/correction`, which is this
`h`.
