21 mutants not caught before this row; 11 killed by this row (6 of them only when the tests build with `--features simd`); 10 listed as equivalent.

This audit uses cargo-mutants 27.1.0. Production code is unchanged. Each mutant was also applied by hand,
the tests were run, and the change was undone. Original locations are those of the work packet; lines in
`src/brent.rs`, `src/chandrupatla.rs` and `src/ridders.rs` have since moved down by 3.

## Killed

| Original location | Mutation | Test |
|---|---|---|
| `src/batch.rs:174`, `ordered` | `<` to `<=` | `batch_signed_zero_brackets_match_the_scalar_solvers` |
| `src/brent.rs:92`, bracket ordering in `brent` | `<` to `<=` | `brent_signed_zero_bracket_keeps_negative_zero_low` |
| `src/brent.rs:159`, `next_point` | `>` to `>=` | `brent::tests::previous_step_exactly_at_min_step_bisects` |
| `src/brent.rs:161`, `next_point` | `>` to `>=` | `brent::tests::equal_magnitudes_at_a_and_b_bisect` |
| `src/chandrupatla.rs:80`, bracket ordering in `chandrupatla` | `<` to `<=` | `chandrupatla_signed_zero_bracket_keeps_negative_zero_low` |
| `src/simd/mod.rs:8`, `enabled` | body to `true` | `kernel_name_follows_the_environment_and_the_cpu` (simd) |
| `src/simd/mod.rs:8`, `enabled` | body to `false` | `kernel_name_follows_the_environment_and_the_cpu` (simd, AVX2 and FMA host) |
| `src/simd/mod.rs:23`, `enabled` | `!=` to `==` | `kernel_name_follows_the_environment_and_the_cpu` (simd) |
| `src/simd/mod.rs:23`, `enabled` | `&&` to `\|\|` | `kernel_name_follows_the_environment_and_the_cpu` (simd) |
| `src/simd/mod.rs:38`, `kernel_name` | body to `""` | `kernel_name_follows_the_environment_and_the_cpu` (simd) |
| `src/simd/mod.rs:38`, `kernel_name` | body to `"xyzzy"` | `kernel_name_follows_the_environment_and_the_cpu` (simd) |

The module `src/simd/mod.rs` is compiled only with the opt-in feature `simd` (`src/lib.rs`, `#[cfg(feature = "simd")] mod simd;`).
The command of the row builds the default features, so it still reports the six `simd` mutants above as
MISSED: under that build no test can reach them. With `--features simd` the new tests kill them.

## Equivalent

| Original location | Mutation | Code fact |
|---|---|---|
| `src/batch/kernel.rs:42`, `chandrupatla_propose` | `<` to `<=` | When `a == b` the width `hi - lo` is a zero, so `options.converged` returns true and the lane stops with `TOLERANCE` before `lo` or `hi` is used again. |
| `src/batch/kernel.rs:57`, `chandrupatla_propose` | `xi > 0` to `>=` | At `xi == 0` the other bounds ask `phi > 0` and `phi < 0` together, which is false. |
| `src/batch/kernel.rs:57`, `chandrupatla_propose` | `xi < 1` to `<=` | At `xi == 1` the other bounds ask `phi > 1` and `phi < 1` together, which is false. |
| `src/brent.rs:148`, `next_point` | `<` to `<=` | `next_point` runs only after `converged` is false, so `b != c` and both orders give the same `(lo, hi)`. |
| `src/brent.rs:188`, `next_point` | `<` to `<=` | At `\|step\| == min_step` the step has the sign of `half` (it is `half`, or a proposal with `proposal * half > 0`), so `min_step.copysign(half)` equals `step`. |
| `src/brent.rs:195`, `next_point` | `<` to `<=` | The branch needs `b == c`, which cannot occur after `converged` is false. |
| `src/chandrupatla.rs:149`, `next_point` | `xi > 0` to `>=` | At `xi == 0` the other bounds ask `phi > 0` and `phi < 0` together, which is false. |
| `src/chandrupatla.rs:149`, `next_point` | `xi < 1` to `<=` | At `xi == 1` the other bounds ask `phi > 1` and `phi < 1` together, which is false. |
| `src/ridders.rs:162`, `correction` | `>` to `>=` | Callers pass bracket values with opposite signs (a zero value stops with `ExactZero` first), so `f_lo == f_hi` cannot occur. |
| `src/simd/mod.rs:20`, `enabled` | `&&` to `\|\|` | On a host that has both AVX2 and FMA both operands are true, so `\|\|` gives the same result; only a host without one of them can tell. |

## Note on the real code

`bisect_batch` reports the bracket of a lane `[-0.0, +0.0]` as `(+0.0, -0.0)`, while `chandrupatla_batch`
and the scalar solvers keep the given order of the two zeros. This row does not change it.
