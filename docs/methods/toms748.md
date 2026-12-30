# Methods of src/toms748.rs

## toms748

Calculates a root in a bracket `[a, b]` (either order) with `f(a)` and `f(b)` of opposite sign, from inverse
cubic interpolation, Newton steps on a quadratic, and a double-length secant step. Units: `x` in U, `f` in V;
`xtol` in U, `rtol` and the interpolation ratios have no unit. The steps are those of the code in
`src/toms748.rs`; the paper (Alefeld, Potra and Shi 1995) was not read, and nothing here claims that the code
equals the algorithm of the paper in every detail.

The code does:

1. `start` checks the ends and the options. A zero at an end ends the call. The state is the bracket with its
   two values `a`, `b`, the two last discarded points `d` and `e` (none at first), a phase number 0 to 4 and
   the width bound `old_halfwidth`.
2. Each pass of the loop: `best` is the end with the smaller `|f|`. Stop with `Tolerance` when
   `options.converged`, with `NoProgress` when `a` and `b` are neighbouring floats. In phase 4, when the width
   is at most `old_halfwidth` (the cycle halved the bracket), set the phase to 1 and begin the pass again
   without a call of `f`.
3. In phase 0 or 1 a new cycle starts: `IterationLimit` when `max_iter` cycles are used; otherwise count a
   cycle and set `old_halfwidth` to half the width.
4. `next_point` chooses `x` by the phase:
   - phase 0: the secant point of `(a, b)` (ordinates scaled by the larger `|f|`).
   - phases 1 and 2: the inverse cubic through `a`, `b`, `d` and `e` (Neville's scheme for `x` as a function
     of `f`, evaluated at `f = 0`), when both `d` and `e` exist. It is NaN when two ordinates are within
     `32 eps` of each other (relative to the larger). When the candidate is not strictly inside `(a, b)`: Newton
     steps on the quadratic through `a`, `b` and `d` (in `t = (x - a)/(b - a)`; 2 steps in phase 1, 3 in phase
     2; the start is the end where the curvature has the sign opposite to `f(a)`), or the secant point when
     `d` does not exist.
   - phase 3: `step = 2 (secant(a, b) - best)`. When `|step|` is above the half width or below a quarter of the
     width, the midpoint; otherwise `best + step`.
   - phase 4: the midpoint.
5. The point is replaced by the midpoint when it is not finite or not in `[a, b]`; then it is moved to keep a
   distance `margin = min(tol(best)/2, halfwidth/2)` from both ends (and at least one float from each end).
6. Evaluate `f(x)`. An exact zero stops with `ExactZero`. Otherwise `e = d`; `x` takes the place of the end
   whose `f` has the same sign as `f(x)` (`b` when `f(a)` and `f(x)` have opposite signs, else `a`); the
   replaced end becomes `d`. The phase goes 0 to 1 to 2 to 3 to 4, and 4 goes to 1.

A cycle (phases 1 to 4) makes at most four evaluations; if the bracket has not halved after phase 3, the
bisection of phase 4 makes the halving sure. The result is the end with the smaller `|f|`, with the bracket,
the iteration count and the evaluation count.

Valid range and errors: finite ends, `xtol` and `rtol` finite and at least 0, `max_iter` at least 1, a continuous
`f`. Errors: `InvalidInput`, `NoSignChange`, `NonFiniteValue`, `IterationLimit`.

Source: Alefeld, Potra and Shi (1995), doi 10.1145/210089.210111. The paper was not read (its title and
publication data were checked in the Crossref register on 2026-12-25; the spec took it from the source list
of SciPy 1.16.3). The ACM TOMS Fortran code was not read. The function is in the gap list.
