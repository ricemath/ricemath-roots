Not caught before this row: 15. Killed by this row: 6 (only in a `--features simd` run). Listed as equivalent: 8. The other 1 depends on the CPU.

# Mutants of src/simd/mod.rs, src/batch/kernel.rs, src/brent.rs, src/chandrupatla.rs

The 6 kills were checked by hand: each change was made, the new test was run and failed, and the change was
undone. The mutation tool was not run again for this document.

The mutation command uses the default features, which do not compile `src/simd/`. It therefore reports all
7 `src/simd/mod.rs` mutants as MISSED, the 6 killed ones included.

## Killed with `--features simd`

Test: `tests/mutants_12_src_mod_kernel.rs::only_the_scalar_override_turns_the_vector_kernel_off`, on an
x86-64 CPU with AVX2 and FMA. It asks fresh processes for the kernel with the override unset, set to
`scalar` and set to another word.

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:8:5 (`enabled`) | replace with `false` | The unset case expects the vector kernel and gets `scalar`. |
| src/simd/mod.rs:8:5 (`enabled`) | replace with `true` | The `scalar` case expects `scalar` and gets the vector kernel. |
| src/simd/mod.rs:23:69 (`enabled`) | `!=` to `==` | The unset case expects the vector kernel and gets `scalar`. |
| src/simd/mod.rs:23:85 (`enabled`) | `&&` to `\|\|` | The `scalar` case expects `scalar` and gets the vector kernel. |
| src/simd/mod.rs:38:5 (`kernel_name`) | replace with `""` | No case expects an empty name. |
| src/simd/mod.rs:38:5 (`kernel_name`) | replace with `"xyzzy"` | No case expects this name. |

## Depends on the CPU (not equivalent, not killed)

| Location | Mutation | Reason |
|---|---|---|
| src/simd/mod.rs:20:55 (`enabled`) | `&&` to `\|\|` | The two operators differ only when the CPU reports exactly one of AVX2 and FMA, which a test cannot set. |

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/batch/kernel.rs:42:29 (`chandrupatla_propose`) | `<` to `<=` | The arms give different bits only for ends `0.0` and `-0.0`, whose width 0 meets every valid tolerance, so `converged` stops the lane and the order of `lo` and `hi` has no effect. |
| src/batch/kernel.rs:57:15 (`chandrupatla_propose`) | `>` to `>=` | At `xi == 0` the same guard also needs `phi > 0` and `phi < 0`, so it stays false. |
| src/batch/kernel.rs:57:31 (`chandrupatla_propose`) | `<` to `<=` | At `xi == 1` the same guard also needs `phi > 1` and `phi < 1`, so it stays false. |
| src/chandrupatla.rs:152:11 (`next_point`) | `>` to `>=` | At `xi == 0` the same guard also needs `phi > 0` and `phi < 0`, so it stays false. |
| src/chandrupatla.rs:152:27 (`next_point`) | `<` to `<=` | At `xi == 1` the same guard also needs `phi > 1` and `phi < 1`, so it stays false. |
| src/brent.rs:151:25 (`next_point`) | `<` to `<=` | The arms differ only when `b == c`, and then `half` is zero, no proposal is accepted and the interior check sets `x` to `midpoint` for either order of `lo` and `hi`. |
| src/brent.rs:191:34 (`next_point`) | `<` to `<=` | At `step.abs() == min_step`, `step` has the sign of `half` (it is `half` or a proposal with `proposal * half > 0`), so `min_step.copysign(half)` is `step`. |
| src/brent.rs:198:18 (`next_point`) | `<` to `<=` | The arms differ only when `b == c`, and then no `x` satisfies `lo < x && x < hi`, so `x` is set to `midpoint`. |

No mutant showed a defect in the real code.
