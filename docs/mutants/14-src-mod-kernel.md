15 mutants were not caught before this row, 0 are killed by this row, 15 are listed as equivalent.

The 8 mutants in kernel.rs, brent.rs and chandrupatla.rs equal the real code at every input. The 7 mutants in src/simd/mod.rs equal it in the default-feature build that the mutation run uses, because `mod simd` is compiled only with the feature `simd`. The gate runs the tests of that feature.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/batch/kernel.rs:42 `chandrupatla_propose` | `a < b` to `a <= b` | At a == b both branches give (lo, hi) = (a, a), and with NaN both comparisons are false. |
| src/batch/kernel.rs:57 `chandrupatla_propose` | `xi > 0` to `xi >= 0` | At xi = 0 the test needs phi > 1 - sqrt(1) = 0 and phi < sqrt(0) = 0, which no phi meets. |
| src/batch/kernel.rs:57 `chandrupatla_propose` | `xi < 1` to `xi <= 1` | At xi = 1 the test needs phi > 1 - sqrt(0) = 1 and phi < sqrt(1) = 1, which no phi meets. |
| src/brent.rs:151 `next_point` | `b < c` to `b <= c` | At b == c both branches give (lo, hi) = (b, b). |
| src/brent.rs:191 `next_point` | `step.abs() < min_step` to `<=` | At equality `min_step.copysign(half)` equals `step`, because step is either `half` or a proposal with the sign of `half`. |
| src/brent.rs:198 `next_point` | `b < c` to `b <= c` | At b == c, lo == hi, so the check `lo < x && x < hi` fails for either neighbour and x becomes the midpoint b. |
| src/chandrupatla.rs:152 `next_point` | `xi > 0` to `xi >= 0` | Same fact as src/batch/kernel.rs:57: at xi = 0 the phi window is empty. |
| src/chandrupatla.rs:152 `next_point` | `xi < 1` to `xi <= 1` | Same fact as src/batch/kernel.rs:57: at xi = 1 the phi window is empty. |
| src/simd/mod.rs:8 `enabled` | body replaced by `false` | `mod simd` is not compiled by default (src/lib.rs); with `simd` the override-unset case in tests/mutants_12_src_mod_kernel.rs fails on it. |
| src/simd/mod.rs:8 `enabled` | body replaced by `true` | Same fact; with `simd` the override "scalar" case in tests/mutants_12_src_mod_kernel.rs fails on it. |
| src/simd/mod.rs:20 `enabled` | `avx2 && fma` to `avx2 \|\| fma` | The two forms differ only on a CPU that has exactly one of avx2 and fma, which a test cannot create. |
| src/simd/mod.rs:23 `enabled` | `!= Ok("scalar")` to `==` | Same default-build fact; with `simd` the override cases in tests/mutants_12_src_mod_kernel.rs fail on it. |
| src/simd/mod.rs:23 `enabled` | `&&` to `\|\|` | Same default-build fact; with `simd` the override "scalar" case gives a vector name instead of "scalar". |
| src/simd/mod.rs:38 `kernel_name` | body replaced by `""` | Same default-build fact; with `simd` the known-name check in tests/mutants_14_src_mod_kernel.rs fails on it. |
| src/simd/mod.rs:38 `kernel_name` | body replaced by `"xyzzy"` | Same fact as the line above. |
