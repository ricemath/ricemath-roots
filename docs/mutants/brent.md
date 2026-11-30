Previously uncaught: 75; killed by this row: 66; equivalent: 9.

All locations refer to `src/brent.rs`; production code is unchanged.
The public tests use exact affine zeros, rational interpolation targets, floating-point
boundaries, and invariance under binary changes of units; no fixtures were edited.

| Location | Mutation | Equivalence reason |
|---|---|---|
| 68:29 | `<` to `<=` | Equal ends produce the same ordered pair, and convergence returns before an iteration with equal ends. |
| 101:32 | `>` to `>=` | The retained previous step spans at least the current bracket, whose unconverged width exceeds twice `min_step`, so equality cannot enable interpolation. |
| 103:25 | `>` to `>=` | Equal same-sign ordinates make inverse interpolation nonfinite, while equal opposite-sign ordinates give a secant half-step rejected by the strict recent-step cap, so both cases bisect. |
| 118:44 | `-` to `+` | The shrink guard and recent-step cap already reject inverse proposals beyond the half-bracket and secant proposals lie within it, so enlarging the first bound cannot admit a proposal. |
| 128:38 | `<` to `<=` | At equality the accepted step already has the magnitude `min_step` and the direction of `half`, so either branch gives the same movement. |
| 135:22 | `<` to `<=` | The convergence check has already returned for equal `b` and `c`, so the direction comparison never sees equality. |
| 138:17 | `<` to `<=` | A rounded-away movement is advanced one float before this guard, and adjacency was checked earlier, so the proposed point cannot equal `lo`. |
| 138:26 | `<` to `<=` | The half-step, minimum-step and interpolation bounds keep the proposal short of the opposite end, while the one-float correction follows an adjacency check, so the point cannot equal `hi`. |
| 138:21 | `&&` to `\|\|` | Every reachable proposal is finite and strictly interior after the movement bounds and one-float correction, so both predicates accept it. |

The acceptance-limit comparison at 119:51 is observable: accepting the same point
as bisection retains different interpolation history, which changes the next probe.
The regression test checks that subsequent probe rather than only the first point.
Mutation runs use cargo-mutants 27.1.0 with two jobs to obey the repository CPU limit.
