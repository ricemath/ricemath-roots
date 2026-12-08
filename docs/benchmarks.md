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
