Before: 70 missed; killed by this row: 64; proven equivalent: 6.

The audit uses cargo-mutants 27.1.0, two workers (the repository CPU limit), and public API tests in `tests/mutants_other_solvers.rs`; generated fixtures and production sources are unchanged. The supplied set was checked separately: 63 caught in the 70-case sweep, then the remaining overflow division caught after tightening its projection tolerance.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| chandrupatla.rs:55:29 | `<` to `<=` | The two live bracket endpoints are distinct, so equality cannot change their ordering. |
| chandrupatla.rs:90:15 | `>` to `>=` | At xi=0 the remaining bounds require phi>0 and phi<0 simultaneously. |
| chandrupatla.rs:90:31 | `<` to `<=` | At xi=1 the remaining bounds require phi>1 and phi<1 simultaneously. |
| ridders.rs:102:33 | `>` to `>=` | The live endpoint ordinates have strictly opposite signs, so they cannot be equal. |
| newton.rs:167:38 | `||` to `&&` | A zero or nonfinite first derivative still produces a nonfinite candidate or the just-evaluated endpoint, both replaced by the midpoint before the next evaluation. |
| newton.rs:167:57 | `||` to `&&` | Invalid derivatives still produce a nonfinite candidate or the just-evaluated endpoint, both replaced by the midpoint before the next evaluation. |

Rechecked survivor: `itp.rs:56:26`, `-` to `/`, is caught by the tightened overflowing-width test because the altered half-width changes the projected evaluation point.

Timeout audit (all eight supplied mutations; these are not equivalence claims):

| Location | Mutation | Iteration limit and termination fact |
|---|---|---|
| itp.rs:56:16 | `*` to `+` | Setup has no iteration counter; the erroneous half-width may become infinite, while budget saturates at MAX forever. |
| itp.rs:56:16 | `*` to `/` | Setup has no iteration counter; the erroneous half-width may become infinite, while budget saturates at MAX forever. |
| itp.rs:56:31 | `*` to `+` | Setup has no iteration counter; the erroneous half-width can overflow to infinity, while budget saturates at MAX forever. |
| itp.rs:56:31 | `*` to `/` | Setup has no iteration counter; the erroneous half-width may become infinite, while budget saturates at MAX forever. |
| itp.rs:68:18 | `<` to `<=` | Setup has no iteration counter; initial_half=MAX and budget=MAX make the saturated loop repeat forever. |
| itp.rs:69:26 | `*` to `+` | Setup has no iteration counter; adding two can round back to budget below initial_half and repeat forever. |
| itp.rs:69:26 | `*` to `/` | Setup has no iteration counter; dividing budget by two cannot reach a larger positive initial_half. |
| newton.rs:145:20 | `+=` to `*=` | The counter stays zero and disables the endpoint safeguard too, so f=x-1 with supplied derivative 1/2 can cycle between 0 and 2 forever. |

The genuine ITP setup doubles a positive budget toward a finite half-width; the genuine Newton counter increments toward max_iter. No production fix is included.
