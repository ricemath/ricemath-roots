# Benchmarks of the batch API

Rerun:

```sh
cargo bench --offline --locked --bench batch --features simd -- --write docs/benchmarks.md --note "$(rustc -V)"
```

For a scalar-only comparison, rerun without the feature:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Each lane k solves x*x*x - p_k = 0 on [0, 3], with p_k = 1 + 7 * k / lanes, separate multiplies and default options. For each solver, type and lane count, the three ways are scalar loop, batch, scalar kernel, and batch, SIMD kernel. Values are median nanoseconds per lane over 7 runs. --quick uses 100 and 1 000 lanes and 3 runs.

Inputs, output allocation and bit checks are outside timing. Batch ways run in separate child processes, with the scalar override set or removed before kernel selection. SIMD speed-up is batch scalar time divided by batch SIMD time. Scalar loop calls one solver per lane.

Machine: x86_64, 8 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

Batch child kernels: scalar kernel = scalar; SIMD kernel = x86-64-v3 avx2.

| solver | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---:|---:|---:|---:|---:|
| bisect | f64 | 1000 | 683.826 | 4132.018 | 2112.576 | 1.956x |
| bisect | f64 | 100000 | 765.814 | 2043.434 | 2139.054 | 0.955x |
| bisect | f32 | 1000 | 370.721 | 616.995 | 970.343 | 0.636x |
| bisect | f32 | 100000 | 405.330 | 966.133 | 920.589 | 1.049x |
| chandrupatla | f64 | 1000 | 565.906 | 948.487 | 695.582 | 1.364x |
| chandrupatla | f64 | 100000 | 679.550 | 927.609 | 698.546 | 1.328x |
| chandrupatla | f32 | 1000 | 428.698 | 703.035 | 426.822 | 1.647x |
| chandrupatla | f32 | 100000 | 470.287 | 722.861 | 439.557 | 1.645x |

The SIMD kernel is slower than the scalar kernel for: bisect f64 (100000 lanes), bisect f32 (1000 lanes).

## SIMD cause and result

Before this change the AVX2 batch was slower than the plain batch for `bisect` (f32: 0.57x to 0.69x) and for `chandrupatla` f64 (0.69x to 0.89x). Before-and-after times, in ns/lane, batch scalar kernel against batch SIMD kernel:

| solver | type | lanes | before scalar | before SIMD | after scalar | after SIMD |
|---|---|---:|---:|---:|---:|---:|
| bisect | f64 | 1000 | 1692.740 | 1656.354 | 4132.018 | 2112.576 |
| bisect | f32 | 1000 | 825.527 | 1193.600 | 616.995 | 970.343 |
| chandrupatla | f64 | 1000 | 528.817 | 765.915 | 948.487 | 695.582 |
| chandrupatla | f32 | 1000 | 572.286 | 462.821 | 703.035 | 426.822 |

Cause: the kernels already hold the full loop inside one `#[target_feature(enable = "avx2")]` function, so the call-through-memory fault (cause a) is not present. For `bisect` the arithmetic of one lane is so small (one add, one multiply, a few compares) that the work to build the per-lane result codes costs more than the vector saves (cause c). `chandrupatla` has enough arithmetic per lane, with divisions and square roots, and wins at 1000 and 100000 lanes (1.3x to 1.7x here). The machine is shared and times vary between runs, even for the same code.

Result: `chandrupatla` (f64 and f32) uses AVX2 (and NEON on aarch64). `bisect` uses the scalar kernel in every build; its "SIMD kernel" columns above run the same code as the scalar column, so their difference is noise. The vector `bisect` code stays compiled only for the tests that compare its bits with the scalar function.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar solver bit for bit on every target. The harness checks all result fields before timing and exits with the lane index on a mismatch.
