29 previously uncaught mutants; 17 killed; 12 equivalent.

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

The three interior-check mutations at original `src/brent.rs:166` (now `196`) are covered
by mirrored unit tests around 1 and -1: unequal ulp sizes allow an inverse proposal to round
onto the opposite bracket end, and the observable proposal must instead be the midpoint.

## Regression coverage

`tests/mutants_7_brent_kernel.rs` checks both adjacency rounding directions, interpolation
clamping, an underflowed interpolation fraction, and fresh-process kernel selection.
Existing Brent integration tests retain public residual-tie and step-history coverage.
The private Newton test checks that each nonfinite derivative produces a NaN proposal.
The private Brent test uses inverse data with exact zero 92/35 and checks that the tolerance
margin instead selects the midpoint 2, including the saved bisection step history.
The existing scalar-kernel unit tests check exact phi admissibility boundaries.

## Measurement and coverage gaps

The requested default-feature sweep also generates SIMD mutations even though that module is
feature-disabled; these results are coverage gaps rather than evidence of equivalence.
A separate `--features simd` sweep exercises the seven SIMD-selection mutants.
All 29 listed mutations were measured: the 21-mutation scalar run caught six; its fifteen
survivors included eleven equivalents and four Brent cases subsequently caught by the new
private tests (one tolerance-limit mutant and three endpoint-rounding mutants).
The feature-enabled eight-mutation run caught all seven SIMD mutations and left the remaining
Chandrupatla ordering equivalent. The two Newton mutations were also independently caught.
No listed mutation timed out.

The full 491-mutation before/after sweeps were started but interrupted because rebuilds took
up to 144 seconds each; the required complete broad comparison remains unfinished.
The narrower runs above establish the counts for the original 29, not a claim that every
mutation generated from the six entire modules has been assessed.
The partial broad baseline also timed out at `src/brent.rs:148:25`, `<` to `>` in
`next_point`; this is outside the original 29 and needs an isolated rerun before classification.

The native x86-64 dispatch and both partial AVX2/FMA feature combinations were exercised;
partial feature combinations use optional `qemu-x86_64` and are skipped where it is absent.
These runs do not execute native aarch64 NEON dispatch; that architecture remains a native
hardware coverage gap, with cross-target validation delegated to the project gate.

## Killed mutations and proving tests

| Original location | Mutation | Test |
|---|---|---|
| `batch/kernel.rs:24:33` | `<` to `<=` | `batch_adjacency_stops_for_both_midpoint_rounding_directions` |
| `batch/kernel.rs:60:51` | `>` to `>=` | `an_underflowed_interpolation_fraction_uses_the_midpoint` |
| `batch/kernel.rs:65:38` | `-` to `+`, `-` to `/` | `chandrupatla_clamps_interpolation_to_the_tolerance_margin` |
| `brent.rs:146:44` | `-` to `+` | `brent::tests::tolerance_reduces_the_inverse_step_acceptance_limit` |
| `brent.rs:166:17,21,26` | `<` to `<=` (both), `&&` to `||` | `brent::tests::rounded_interpolation_at_either_endpoint_returns_the_midpoint` |
| `newton.rs:227:38,57` | `||` to `&&` (both) | `newton::tests::nonfinite_derivatives_produce_an_unusable_proposal` |
| `simd/mod.rs:8` | return `false`, return `true` | `kernel_selection_obeys_override_in_a_fresh_process` |
| `simd/mod.rs:20:55` | `&&` to `||` | Same test, QEMU with exactly one CPU feature disabled |
| `simd/mod.rs:23:69,85` | `!=` to `==`, `&&` to `||` | Same test, fresh processes with absent, exact, and inexact overrides |
| `simd/mod.rs:38` | return `""`, return `"xyzzy"` | Same test, exact public kernel name |

## Gate validation

Rust tests, formatting, clippy, no_std and cross-target checks passed in the gate.
The first full gate reached Go linting and failed on a read-only staticcheck cache;
a full rerun uses `XDG_CACHE_HOME="$PWD/target/gate-cache"` and must finish with `GATE GREEN`.
