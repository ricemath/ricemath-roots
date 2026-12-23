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

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

Batch child kernels: scalar kernel = scalar; SIMD kernel = x86-64-v3 avx2.

| solver | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---:|---:|---:|---:|---:|
| bisect | f64 | 1000 | 604.032 | 1692.740 | 1656.354 | 1.022x |
| bisect | f64 | 100000 | 604.309 | 1820.308 | 1739.978 | 1.046x |
| bisect | f32 | 1000 | 320.062 | 825.527 | 1193.600 | 0.692x |
| bisect | f32 | 100000 | 281.795 | 562.886 | 992.660 | 0.567x |
| chandrupatla | f64 | 1000 | 467.819 | 528.817 | 765.915 | 0.690x |
| chandrupatla | f64 | 100000 | 451.856 | 543.129 | 607.857 | 0.894x |
| chandrupatla | f32 | 1000 | 272.701 | 572.286 | 462.821 | 1.237x |
| chandrupatla | f32 | 100000 | 277.375 | 492.802 | 321.106 | 1.535x |

The SIMD kernel is slower than the scalar kernel for: bisect f32 (1000 lanes), bisect f32 (100000 lanes), chandrupatla f64 (1000 lanes), chandrupatla f64 (100000 lanes).

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar solver bit for bit on every target. The harness checks all result fields before timing and exits with the lane index on a mismatch.

## WebAssembly SIMD128 pilot

Measured 2026-12-23 with Node v22.22.1 on linux/x64 and rustc 1.100.1.
Reproduce from the repository root:

```sh
bash wasm/build-simd-pilot.sh
nice -n 10 node wasm/bench-simd.mjs
```

The same crate is built with `-C target-feature=-simd128` and
`-C target-feature=+simd128`, in separate target directories. These are scalar
JavaScript solver calls, not the Rust batch SIMD kernels above. Each value solves
`x*x*x - p = 0` on `[0, 3]`, with `p = 1 + 7*k/values`, using default options.
Inputs and bit comparisons are outside timing; callback dispatch and result objects
are included. Both builds warm up for 3,000 calls. The table gives median ns/value
from five samples, alternating which build runs first. The one-value case repeats
1,000 times per sample to reduce timer noise. Speed-up is normal time / SIMD128 time.

| solver | type | values | normal ns/value | SIMD128 ns/value | speed-up |
|---|---|---:|---:|---:|---:|
| `bisect` | f64 | 1 | 11655.399 | 13512.886 | 0.863x |
| `bisect` | f64 | 1000 | 11028.018 | 11082.508 | 0.995x |
| `bisect` | f64 | 100000 | 9781.336 | 8716.188 | 1.122x |
| `bisect` | f32 | 1 | 7124.372 | 6917.640 | 1.030x |
| `bisect` | f32 | 1000 | 7471.153 | 6949.380 | 1.075x |
| `bisect` | f32 | 100000 | 6656.651 | 6576.490 | 1.012x |
| `chandrupatla` | f64 | 1 | 5064.516 | 5202.148 | 0.974x |
| `chandrupatla` | f64 | 1000 | 5250.095 | 5009.195 | 1.048x |
| `chandrupatla` | f64 | 100000 | 4791.356 | 4997.134 | 0.959x |
| `chandrupatla` | f32 | 1 | 4306.892 | 4671.459 | 0.922x |
| `chandrupatla` | f32 | 1000 | 4323.683 | 4501.663 | 0.960x |
| `chandrupatla` | f32 | 100000 | 4239.585 | 4162.733 | 1.018x |

Decision: keep one normal build in the npm package. Neither tested function reaches
1.2x at any measured size or precision (best: 1.122x). Do not extend the second-build
pilot to the other libraries. Timings depend on the host; the gate checks equal bits,
not speed. The default modules are 91,758 bytes (normal) and 89,839 bytes (SIMD128).
The optional loader candidate remains available for experiments with supplied bytes.
