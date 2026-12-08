Not caught before this row: 16. Killed by this row: 1. Listed below: 15 (8 equivalent, 7 in `src/simd/mod.rs`, which the default feature set does not compile).

# Mutants of src/simd/mod.rs, src/batch/kernel.rs, src/brent.rs, src/chandrupatla.rs, src/ridders.rs

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| src/ridders.rs:165:29 (`correction`) | `>` to `>=` | `ridders::tests::equal_endpoint_values_step_toward_lo` (f_lo = f_hi = 0 gives direction -1 and candidate 0; the mutant gives 2) |

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/batch/kernel.rs:42:29 (`chandrupatla_propose`) | `<` to `<=` | The two arms differ only when `a == b`, then `lo` and `hi` hold equal values (at most a different zero sign), and `converged` uses `(b - a).abs()` and every later use of `lo`/`hi` (`next_up`, `next_down`, the clamp) gives the same bits for `0.0` and `-0.0`. |
| src/batch/kernel.rs:57:15 (`chandrupatla_propose`) | `>` to `>=` | At `xi == 0` the guard also needs `phi > 1 - sqrt(1) = 0` and `phi < sqrt(0) = 0`, which no value satisfies, so the guard stays false. |
| src/batch/kernel.rs:57:31 (`chandrupatla_propose`) | `<` to `<=` | At `xi == 1` the guard also needs `phi > 1 - sqrt(0) = 1` and `phi < sqrt(1) = 1`, which no value satisfies, so the guard stays false. |
| src/chandrupatla.rs:152:11 (`next_point`) | `>` to `>=` | Same guard as src/batch/kernel.rs:57: at `xi == 0` the `phi` conditions need `phi > 0` and `phi < 0`. |
| src/chandrupatla.rs:152:27 (`next_point`) | `<` to `<=` | Same guard as src/batch/kernel.rs:57: at `xi == 1` the `phi` conditions need `phi > 1` and `phi < 1`. |
| src/brent.rs:151:25 (`next_point`) | `<` to `<=` | The arms differ only when `b == c`; then `half = 0` makes `proposal * half > 0` false, so the result is `x = midpoint` with `interpolation_width = INFINITY` in both arms. |
| src/brent.rs:191:34 (`next_point`) | `<` to `<=` | At `step.abs() == min_step` the step has the sign of `half` (it is `half` itself or a proposal with `proposal * half > 0`), so `min_step.copysign(half)` equals `step`. |
| src/brent.rs:198:18 (`next_point`) | `<` to `<=` | The arms differ only when `b == c`; then `lo == hi == b`, the check `lo < x && x < hi` is false for every `x`, and `x` is set to `midpoint` in both arms. |

## Not compiled under the mutation command (feature `simd` is off by default)

`src/lib.rs` declares `mod simd` only with `#[cfg(feature = "simd")]`, and the command of the row runs the
default features, so no test of that run can see these mutants. `tests/batch.rs::kernel_name` checks
`batch_kernel()` against the detected kernel in the `--features simd` steps of `tools/gate.sh`, once with the
environment as is and once with `RICEMATH_ROOTS_BATCH_KERNEL=scalar`.

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:8:5 (`enabled`) | replace with `false` | Not compiled by default; with `--features simd` on an AVX2+FMA host, `kernel_name` expects `"x86-64-v3 avx2"` and gets `"scalar"`. |
| src/simd/mod.rs:8:5 (`enabled`) | replace with `true` | Not compiled by default; with `--features simd`, the forced-scalar gate step expects `"scalar"`. |
| src/simd/mod.rs:20:55 (`enabled`) | `&&` to `\|\|` | Not compiled by default; with `--features simd` it differs only on a host that has exactly one of AVX2 and FMA, so it depends on the hardware. |
| src/simd/mod.rs:23:69 (`enabled`) | `!=` to `==` | Not compiled by default; with `--features simd` and the variable not set, `kernel_name` gets `"scalar"` on a SIMD host. |
| src/simd/mod.rs:23:85 (`enabled`) | `&&` to `\|\|` | Not compiled by default; with `--features simd` the forced-scalar gate step gets the SIMD name on a SIMD host. |
| src/simd/mod.rs:38:5 (`kernel_name`) | replace with `""` | Not compiled by default; with `--features simd`, `kernel_name` never expects `""`. |
| src/simd/mod.rs:38:5 (`kernel_name`) | replace with `"xyzzy"` | Not compiled by default; with `--features simd`, `kernel_name` never expects `"xyzzy"`. |

No mutant showed a defect in the real code.
