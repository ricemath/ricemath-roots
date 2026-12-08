Mutants not caught before this row: 15; killed by this row: 6; listed as equivalent: 9.

Line numbers are those of the sources at this row. "Equivalent" means no test can tell the change
from the real code; the one exception (a CPU no test machine can select) is stated in its row.

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `src/batch/kernel.rs:42:29` (`chandrupatla_propose`) | `<` to `<=` | The two differ only for `a == b`, where the width is zero, so `converged` holds for every validated tolerance and the lane stops with `TOLERANCE` without writing `lo`, `hi` or `next`. |
| `src/batch/kernel.rs:57:15` (`chandrupatla_propose`) | `>` to `>=` | At `xi == 0` the later conditions ask for `phi > 0` and `phi < 0` at once, so the branch is not taken either way. |
| `src/batch/kernel.rs:57:31` (`chandrupatla_propose`) | `<` to `<=` | At `xi == 1` the later conditions ask for `phi > 1` and `phi < 1` at once, so the branch is not taken either way. |
| `src/chandrupatla.rs:152:11` (`next_point`) | `>` to `>=` | At `xi == 0` the later conditions ask for `phi > 0` and `phi < 0` at once, so the branch is not taken either way. |
| `src/chandrupatla.rs:152:27` (`next_point`) | `<` to `<=` | At `xi == 1` the later conditions ask for `phi > 1` and `phi < 1` at once, so the branch is not taken either way. |
| `src/brent.rs:151:25` (`next_point`) | `<` to `<=` | The two differ only for `b == c`, where swapping equal ends leaves a zero width, no accepted proposal and no point strictly between them, so the midpoint is returned either way. |
| `src/brent.rs:191:34` (`next_point`) | `<` to `<=` | At `step.abs() == min_step`, `step` is `half` or an accepted proposal with `proposal * half > 0`, so `min_step.copysign(half)` is `step` itself. |
| `src/brent.rs:198:18` (`next_point`) | `<` to `<=` | The two differ only for `b == c`, where no `x` is strictly between `lo` and `hi`, so the next test replaces `x` with the midpoint either way. |
| `src/simd/mod.rs:20:55` (`enabled`) | `&&` to `\|\|` | Differs only on an x86_64 CPU that reports exactly one of AVX2 and FMA, which a test cannot select because the detection reads the CPU it runs on. |

## Killed, but reported MISSED without the `simd` feature

`mod simd` is `#[cfg(feature = "simd")]` in `src/lib.rs`, so the `cargo mutants` command without
`--features simd` does not compile these changes and reports them, and `20:55` above, as MISSED.
With `--features simd` on an x86_64 CPU with AVX2 and FMA, `tests/mutants_12_src_mod_kernel.rs`
fails on each of them.

| Location | Mutation | Reason it is MISSED without the feature |
|---|---|---|
| `src/simd/mod.rs:8:5` (`enabled`) | body to `false` | The module is not compiled. |
| `src/simd/mod.rs:8:5` (`enabled`) | body to `true` | The module is not compiled. |
| `src/simd/mod.rs:23:69` (`enabled`) | `!=` to `==` | The module is not compiled. |
| `src/simd/mod.rs:23:85` (`enabled`) | `&&` to `\|\|` | The module is not compiled. |
| `src/simd/mod.rs:38:5` (`kernel_name`) | result to `""` | The module is not compiled. |
| `src/simd/mod.rs:38:5` (`kernel_name`) | result to `"xyzzy"` | The module is not compiled. |
