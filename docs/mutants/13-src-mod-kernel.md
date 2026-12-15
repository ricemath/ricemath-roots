Not caught before this row: 15. Killed by this row: 0 (6 `src/simd/mod.rs` mutants are killed by `tests/mutants_12_src_mod_kernel.rs` under `--features simd`). Listed as equivalent: 8. The other 1 depends on the CPU.

# Mutants of src/simd/mod.rs, src/batch/kernel.rs, src/brent.rs, src/chandrupatla.rs

No new test was needed. Each of the 8 mutants in `src/batch/kernel.rs`, `src/brent.rs` and `src/chandrupatla.rs` is equivalent
(the reasons are checked in the code, and match `docs/mutants/12-src-mod-kernel.md`). The 7 `src/simd/mod.rs` mutants
are not compiled by the default features, so the command of the row reports them as MISSED. 6 are killed by
`tests/mutants_12_src_mod_kernel.rs` with `--features simd`; the 7th depends on the CPU.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/batch/kernel.rs:42:29 (`chandrupatla_propose`) | `<` to `<=` | The arms differ only when `a == b`, and then `lo` and `hi` are equal (at most a different zero sign) and `converged` stops the lane before `lo` or `hi` is used. |
| src/batch/kernel.rs:57:15 (`chandrupatla_propose`) | `>` to `>=` | At `xi == 0` the same guard also needs `phi > 0` and `phi < 0`, so it stays false. |
| src/batch/kernel.rs:57:31 (`chandrupatla_propose`) | `<` to `<=` | At `xi == 1` the same guard also needs `phi > 1` and `phi < 1`, so it stays false. |
| src/chandrupatla.rs:152:11 (`next_point`) | `>` to `>=` | At `xi == 0` the same guard also needs `phi > 0` and `phi < 0`, so it stays false. |
| src/chandrupatla.rs:152:27 (`next_point`) | `<` to `<=` | At `xi == 1` the same guard also needs `phi > 1` and `phi < 1`, so it stays false. |
| src/brent.rs:151:25 (`next_point`) | `<` to `<=` | The arms differ only when `b == c`, and then `half` is zero, no proposal is accepted and `x` becomes `midpoint` for either order of `lo` and `hi`. |
| src/brent.rs:191:34 (`next_point`) | `<` to `<=` | At `step.abs() == min_step`, `step` has the sign of `half`, so `min_step.copysign(half)` equals `step`. |
| src/brent.rs:198:18 (`next_point`) | `<` to `<=` | The arms differ only when `b == c`, and then no `x` satisfies `lo < x && x < hi`, so `x` becomes `midpoint`. |

## Killed under `--features simd` (by row 12)

| Location | Mutation |
|---|---|
| src/simd/mod.rs:8:5 (`enabled`) | replace with `false`; replace with `true` |
| src/simd/mod.rs:23:69 (`enabled`) | `!=` to `==` |
| src/simd/mod.rs:23:85 (`enabled`) | `&&` to `\|\|` |
| src/simd/mod.rs:38:5 (`kernel_name`) | replace with `""`; replace with `"xyzzy"` |

## Depends on the CPU

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:20:55 (`enabled`) | `&&` to `\|\|` | The operators differ only when the CPU reports exactly one of AVX2 and FMA, which a test cannot set. |

No mutant showed a defect in the real code.
