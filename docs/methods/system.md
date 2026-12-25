# Methods of src/system.rs

Roots of `F(x) = 0` with `n` equations and `n` unknowns, `1 <= n <= 50`. `x` has the unit of the unknowns and
`F` the unit of the equations; `J` (`n * n`, row major) has the unit of `F` per unit of `x`.

## work_len

Definition: the number of elements of the `work` slice for `n` unknowns, `2 n^2 + 11 n`. `carve` cuts `work`
into 11 vectors of `n` elements (`fv`, `fnw`, `xn`, `p`, `pn`, `g`, `t`, `jp`, `beta`, `rd`, `sc`) and 2
matrices of `n * n` elements (`jac`, `qr`): `11 n + 2 n^2`. It is a `const fn` with no error; the solvers
return `InvalidInput` for a `work` that is shorter.

## SystemRoot::x

Definition: the root estimate, the first `n` elements of the stored point; the same slice that the solver
wrote to its `x` argument. No error. Unit: the unknowns.

## SystemRoot::f

Definition: the residual `F(x)` at the root estimate, the first `n` elements of the stored residual. No error.
Unit: the equations.

## solve_system

Calculates a root of `F(x) = 0` from a start point by a trust region method with a forward difference
Jacobian. The code does (the helper functions are in the same file):

1. `validate`: `InvalidInput` for `n` outside 1 to 50, a `work` shorter than `work_len(n)`, a start point that
   is not finite, `f_tol` or `x_tol` that is not finite and at least 0, `max_evals = 0`, or `scale` or `step`
   that does not have `n` finite values above 0.
2. `start`: the scales `sc_j` are the `scale` option, or `|x_j|` (1 when `x_j = 0`). `F` is evaluated at the
   start point. A refused point is `InvalidInput`, a NaN or infinite value is `NonFiniteValue`.
3. The trust radius starts at `d = 100 max(|x/sc|, 1)` (the norm of the scaled point). Each pass first stops
   with `Residual` when `max|F_i| <= f_tol`.
4. When `J` is needed: `fd_jacobian` makes it by forward differences, column `j` with the step
   `sqrt(eps) max(|x_j|, sc_j)` (or the `step` option) and `n` calls of `f`. Column `j` is `(F(x + h e_j) - F(x))/h` times `sc_j`, so `J`
   is the Jacobian for the scaled unknowns `x_j/sc_j` (a Jacobian of the caller is multiplied the same way,
   column by column). If the calls would pass
   `max_evals` the run stops with `EvaluationLimit`. A step that `f` refuses is tried in the other direction;
   both refused is `InvalidInput`.
5. `direction`: Householder QR with column pivoting of a copy of `J` (`factor`); when `J` is not singular the
   Newton step solves `J pN = -F` (`newton_step`). `g = J^T F` and `t = J g` are formed. A `g` that is NaN or
   zero ends with `NoProgress`.
6. `dogleg` chooses the step `p` for the radius `d` (scaled lengths): the Newton step when it is inside `d`;
   otherwise the scaled gradient step `-(d/|g|) g` when the Cauchy point `-(|g|^2/|J g|^2) g` is at or beyond
   `d`; otherwise `pC + t (pN - pC)` with `t` in `[0, 1]` such that the length is `d`. A singular `J` uses the
   Cauchy step only.
7. `trial`: `F` is evaluated at `x + sc p` (one call, counted). The ratio is
   `(|F|^2 - |F_new|^2) / (|F|^2 - |F + J p|^2)`. A refused or non-finite trial has ratio -1 (the step is
   refused, it is not an error). When the predicted reduction is not positive and the actual one is, the ratio
   is 1.
8. The radius: ratio below 0.25 gives `d = |p|/4`; ratio above 0.75 with `|p| >= 0.8 d` gives `d = 2 d`;
   otherwise `d` stays.
9. A step with ratio above `1e-4` is accepted (`accept`): the Broyden update
   `J = J + ((F_new - F - J p) p^T)/(p^T p)` is applied, `x` and `F` move to the new point, and the run
   stops with `Residual` when `max|F_i| <= f_tol`. A step that is at most `x_tol` times `max(|x/sc|, 1)` ends
   with `Step` when `max|F_i| <= sqrt(max(f_tol, eps))` and with `NoProgress` otherwise. After `n` updates
   a new `J` is made.
10. A refused step counts a reject. When the radius is at most `x_tol max(|x/sc|, 1)` the run stops with `Step`
    (small residual) or `NoProgress`. Two rejects in a row (after at least one update) make a new `J`.
11. At most `max_evals` calls of `f` are made (the Jacobian calls of a difference `J` are in this count);
    `EvaluationLimit` ends the run. The result holds `x`, `F(x)`, `max|F_i|`, the counts and the condition
    estimate of the last factorization.

Valid range and errors: `InvalidInput`, `NonFiniteValue` (see `validate`, `start` and `fd_jacobian`). The
point at the end of a run with `NoProgress` may be a local minimum of `|F|` that is not a root.

Source: the method text of the task `ROOTS-SYSTEMS-OF-EQUATIONS-RS` (Powell's hybrid method: dogleg step with
Broyden rank one updates). No paper and no source code was read. Householder QR with column pivoting and
Broyden's update are classical and no text was read for them. This section is the description of what the code
does; it is not a derivation of the convergence. The function is in the gap list.

## solve_system_with_jacobian

The same routine as `solve_system` (both call `solve`), with one change: the Jacobian comes from the caller's
function `jac(x, out)` (row major `out[i n + j] = dF_i/dx_j`) instead of `fd_jacobian`. A `jac` that returns
`false` or gives a non-finite entry is `InvalidInput`. Its calls are counted in `jacobian_evaluations`, not in
`evaluations`, so they do not count against `max_evals`. Source and gap state as for `solve_system`.
