# Methods of src/options.rs

## Options::tolerance

Definition: the width that counts as converged near `x`: `xtol + rtol |x|`. `xtol` has the unit of `x`;
`rtol` has no unit. It does not check the fields. The defaults are `xtol = 2e-12`, `rtol = 4 eps` and
`max_iter = 100` (the defaults of the scipy solvers).

## Options::converged

Definition: true when the bracket `[a, b]` is at most as wide as the tolerance at `x`:
`|b - a| <= xtol + rtol |x|`. It is the stop rule that the solvers use; `x` is the best point of the pass.

## Options::validate

Definition: checks the fields. `xtol` and `rtol` must be finite and at least 0, and `max_iter` at least 1.
It returns `InvalidInput` with the first reason that fails, in the order `xtol`, `rtol`, `max_iter`.
