29 previously uncaught mutants; killed count pending final sweep; equivalent count pending final sweep.

This audit uses cargo-mutants 27.1.0 and the existing regression tests carried into this checkout.
Production code is unchanged. Original locations below refer to the work packet; extraction of
`next_point` has moved some Brent, Chandrupatla, and Newton expressions.

## Equivalent boundary changes

| Original location | Mutation | Code fact |
|---|---|---|
| `src/batch.rs:174`, `ordered` | `<` to `<=` | Live lanes have distinct bracket ends, so equality cannot occur at this helper's callers. |
| `src/batch/kernel.rs:42`, `chandrupatla_propose` | `<` to `<=` | Equal ends converge before a proposal is written, and swapping numerically equal ends leaves that decision unchanged. |
| `src/batch/kernel.rs:57`, `chandrupatla_propose` | `xi > 0` to `xi >= 0` | At xi zero the remaining strict phi bounds require phi both greater than zero and less than zero. |
| `src/batch/kernel.rs:57`, `chandrupatla_propose` | `xi < 1` to `xi <= 1` | At xi one the remaining strict phi bounds require phi both greater than one and less than one. |
| `src/brent.rs:96`, bracket ordering | `<` to `<=` | Opposite-sign bracket ends are distinct whenever this ordering runs. |
| `src/brent.rs:156`, minimum movement | `<` to `<=` | At equality copying the direction of half preserves the already correctly directed nonzero step, while zero movement is repaired by the same next-float branch. |
| `src/brent.rs:163`, next-float direction | `<` to `<=` | The bracket ends b and c are distinct at this branch. |
| `src/chandrupatla.rs:84`, bracket ordering | `<` to `<=` | Opposite-sign live ends a and b are distinct. |
| `src/chandrupatla.rs:119`, interpolation eligibility | `xi > 0` to `>=` | At xi zero the other strict phi bounds are contradictory. |
| `src/chandrupatla.rs:119`, interpolation eligibility | `xi < 1` to `<=` | At xi one the other strict phi bounds are contradictory. |

## Additional Brent invariants

| Original location | Mutation | Code fact |
|---|---|---|
| `src/brent.rs:129` (now `159`), eligibility | `>` to `>=` | In reachable states the saved previous step bounds half the live bracket, so equality with half the tolerance has already stopped at the width check. |
| `src/brent.rs:131` (now `161`), residual improvement | `>` to `>=` | Equal same-sign residuals make inverse differences zero, while equal opposite-sign residuals reset to a secant midpoint rejected by the strict half-previous-step limit. |

The three interior-check mutations at original `src/brent.rs:166` (now `196`) remain under
review: the direction and size safeguards appear to keep proposals strictly interior after
the explicit `x == b` repair, but a complete floating-point reachability proof is not recorded.

## Regression coverage

`tests/mutants_7_brent_kernel.rs` checks residual ties, both adjacency rounding directions,
interpolation clamping, an underflowed interpolation fraction, derivative fallback, fresh-process
kernel selection, and Brent step history at the acceptance limit and at equal residuals.
The private Newton test checks that each nonfinite derivative produces a NaN proposal.
The private Brent test uses inverse data with exact zero 92/35 and checks that the tolerance
margin instead selects the midpoint 2, including the saved bisection step history.
The existing scalar-kernel unit tests check exact phi admissibility boundaries.

## Measurement and coverage gaps

The requested default-feature sweep also generates SIMD mutations even though that module is
feature-disabled; these results are coverage gaps rather than evidence of equivalence.
A separate `--features simd` sweep exercises the seven SIMD-selection mutants.
Final sweep totals and remaining survivors will be recorded here when execution finishes.
