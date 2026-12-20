# Release notes

This file lists what is new for people who use `ricemath-roots`.
Each release has a header with its date. The newest release is first.

## Unreleased

Changes after the last release:

- The SIMD kernels for the batch functions need the opt-in `simd` feature. A default build uses plain scalar code and has no unsafe code.
- The C library has functions that give the details of an error: `rm_roots_error`, `rm_roots_error_f32` and the `rm_roots_<solver>_detail` functions.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- As in 0.1.1, the SIMD kernels for the batch functions need the opt-in `simd` feature. A default build uses plain scalar code and has no unsafe code.
- The repository link of the crate is now https://github.com/ricemath/ricemath-roots.

## Go 0.1.1

- First Go release, for the module `ricemath.com/roots`.
- Solvers: `Bisect`, `Brent`, `TOMS748`, `Chandrupatla`, `ITP`, `Ridders`, `Newton` and `Halley`.
- `ExpandBracket`, `DefaultOptions`, and the error types.

## JavaScript 0.1.1 (2026-12-11)

- First release of `@ricemath/roots` on npm.
- It runs the Rust core as WebAssembly in Node and in the browser, with the same results as the Rust crate.

## Python 0.1.1 (2026-12-11)

- First release of `pyrmathroots` on PyPI.
- It gives the root solvers of the Rust core to Python code.

## Rust 0.1.1 (2026-12-08)

- The crate version is now 0.1.1.

## Rust 0.1.0 (2026-12-08)

- First release of the `ricemath-roots` crate on crates.io.
- Root finding in one variable for `f32` and `f64`: bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, safeguarded Newton and Halley, and bracket expansion.
- Solvers are free functions that return a typed result or a typed error. You can set the tolerances.
- The library works without the standard library (`no_std`), allocates nothing, and uses `libm` as its only dependency.
- Usage examples, and a validation report with the measured number of calls of your function.
