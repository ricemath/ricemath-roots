Previously uncaught: 25; killed by this row: 6; equivalent: 19.

Locations use the function and the operator, because lines have moved since the mutation run.
`cargo mutants` was not run for this row (the tool is not available to the session); each kill
below was confirmed by making the change by hand, running the new test and undoing the change.
Production code is unchanged.

Killed: `batch.rs` `finish` (delete arm `NO_PROGRESS`), by `adjacent_floats_end_a_batch_lane_with_no_progress`;
`kernel.rs` `bisect_propose` (`<=` to `>`), by `bisect_tolerance_uses_the_end_with_the_smaller_or_equal_residual`;
`kernel.rs` `chandrupatla_propose` (`>` to `>=` on `phi`, `<` to `<=` on `phi`), by
`chandrupatla_interpolation_bounds_are_strict_at_exact_values`; `simd/mod.rs` `enabled` (replace with `true`,
the two `&&` to `||`) are checked by `kernel_name_follows_the_detected_cpu_features` and fail only on a machine
that lacks AVX2 or FMA (or that sets the scalar override), so they stay unproven on a machine with both.

| Location | Mutation | Equivalence reason |
|---|---|---|
| batch.rs `ordered` | `<` to `<=` | Equal ends give the same ordered pair either way. |
| kernel.rs `chandrupatla_propose` ordering of `a`, `b` | `<` to `<=` | Equal `a` and `b` give the same `(lo, hi)`, and such a bracket has converged before. |
| kernel.rs `chandrupatla_propose` `xi > 0` | `>` to `>=` | At xi=0 the remaining bounds need phi>0 and phi<0 at once. |
| kernel.rs `chandrupatla_propose` `xi < 1` | `<` to `<=` | At xi=1 the remaining bounds need phi>1 and phi<1 at once. |
| brent.rs ordering of `b`, `c` | `<` to `<=` | The convergence check has returned for equal `b` and `c`. |
| brent.rs `previous_step.abs() > min_step` | `>` to `>=` | The retained step spans the bracket, whose unconverged width exceeds twice `min_step`, so equality cannot occur. |
| brent.rs `fa.abs() > fb.abs()` | `>` to `>=` | Equal same-sign ordinates give a nonfinite proposal and equal opposite-sign ordinates give a half-step rejected by the strict cap, so both bisect. |
| brent.rs `limit` `1.5 * half.abs() - min_step * HALF` | `-` to `+` | The shrink guard and the recent-step cap already reject proposals beyond the half-bracket. |
| brent.rs `step.abs() < min_step` | `<` to `<=` | At equality the step has magnitude `min_step` and the direction of `half`, so both branches move the same. |
| brent.rs `b < c` in the rounded-away guard | `<` to `<=` | Convergence has already returned for equal `b` and `c`. |
| brent.rs `lo < x` | `<` to `<=` | A rounded-away movement is advanced one float and adjacency was checked, so `x` cannot equal `lo`. |
| brent.rs `x < hi` | `<` to `<=` | The step bounds and the one-float correction keep `x` short of `hi`. |
| brent.rs `lo < x && x < hi` | `&&` to `\|\|` | Every reachable `x` is strictly interior, so both predicates accept it. |
| chandrupatla.rs ordering of `a`, `b` | `<` to `<=` | The two live endpoints are distinct. |
| chandrupatla.rs `xi > 0` | `>` to `>=` | At xi=0 the remaining bounds need phi>0 and phi<0 at once. |
| chandrupatla.rs `xi < 1` | `<` to `<=` | At xi=1 the remaining bounds need phi>1 and phi<1 at once. |
| newton.rs `solve` candidate guard, first `\|\|` | `\|\|` to `&&` | A zero or nonfinite derivative gives a nonfinite candidate, which is replaced by the midpoint before the next evaluation. |
| newton.rs `solve` candidate guard, second `\|\|` | `\|\|` to `&&` | Invalid derivatives give a nonfinite candidate or the just-evaluated end, both replaced by the midpoint. |
| simd/mod.rs `enabled` (the `std` branch) | `&&` to `\|\|` in `avx2 && fma` | On a machine with both features the two forms agree; only a machine with exactly one differs. |
