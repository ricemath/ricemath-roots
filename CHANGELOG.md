# Release notes

This file lists what is new for people who use `ricemath-roots`.
Each release has a header with its date. The newest release is first.

## Unreleased

Changes after the last release:

- The C library and Python (ctypes) have the real root count and isolation functions of `ricemath_roots::sturm` (`rm_roots_count_real_roots`, `rm_roots_real_roots` and others; new status 8 `RM_ROOTS_OVERFLOW`).
- The real root count and isolation functions are also in Java, C#, Perl, Fortran, MATLAB and Octave, R and COBOL (`roots_count_real_roots` in R; none for `sturm_sequence` and `square_free_part`).
- Go, Ada (`Ricemath_Roots.Sturm`) and the Excel add-in (`ROOTS.COUNT_REAL_ROOTS`, `ROOTS.REAL_ROOTS` and 10 more) have the real root count and isolation functions; none for `sturm_sequence` and `square_free_part` in Excel.
- JavaScript and WebAssembly have the real root count and isolation functions (`countRealRoots`, `realRoots` and 10 more; `BigInt` or safe integers).
- The real root count and isolation functions are now in Go (`CountRealRoots`, `RealRoots` and the 12 others, a native port).
- The polynomial roots (`quadratic_roots`, `cubic_roots`, `polynomial_roots`, `polynomial_root_errors`, `polynomial_roots_work_len`) are now in Go, Ada, JavaScript and WebAssembly and the Excel add-in.
- The source rule of the owner (2026-12-25) is in `AGENTS.md`, section 1: only public academic papers, government publications and open source works with a licence that fits MIT OR Apache-2.0; no paid standard. No result changed.
- The crates.io package includes the `benches/` folder, and the gate checks that every named bench, test and example of `Cargo.toml` is in the package file list.
- The coverage tests of Kotlin, PHP, Swift and Visual Basic read the C header and `docs/language-coverage.md`; no Swift test skips, and `swift/Package.swift` has no `unsafeFlags`.

- The system solvers are also in Kotlin (`solveSystem`, `solveSystemWithJacobian`, `systemWorkLen`, `systemOptionsDefault`, `F32` twins) and in Visual Basic (through the C# methods; the VBA module declares the C functions). C# has a public `Roots.SystemWorkLen`.
- The system solvers are also in PHP (`Roots::solveSystem`, `solveSystemWithJacobian`, `systemWorkLen`, `systemOptionsDefault`, `F32` twins) and in Swift (`solveSystem`, `solveSystemWithJacobian`, `systemWorkLen`, `systemOptionsDefault(for:)`, for `Double` and `Float`). Their lines are removed from `docs/language-coverage.md`.
- The system solvers are also in Go (`SolveSystem`), Ada (`Solve_System`) and JavaScript (`solveSystem`); the Excel add-in has none, and its page says why.
- The system solvers are in the C library (`rm_roots_solve_system`, `rm_roots_solve_system_with_jacobian`, `_f32` twins), in Python (ctypes), in C#, in Fortran, in Java, in Perl and in R.
- Python: the wheels workflow builds a source package and wheels for free-threaded Python 3.14t (artifacts named `extra-*`, not published); the `ctypes` layer can load the C exports from the pyo3 module file.
- New module `ricemath_roots::sturm`: exact count of the distinct real roots of an integer polynomial (Sturm sequences), isolating intervals and refinement (`count_real_roots`, `count_real_roots_in`, `isolate_real_roots`, `real_roots` and others); `i128` checked arithmetic, error `Overflow`, no allocation.
- New module `ricemath_roots::polynomial`: all roots of a real polynomial (Aberth-Ehrlich), `quadratic_roots`, `cubic_roots`, `polynomial_root_errors` and `polynomial_roots_work_len`; no allocation.
- Polynomial roots over the C library (`rm_roots_quadratic`, `rm_roots_cubic`, `rm_roots_polynomial`, `rm_roots_polynomial_errors`, `rm_roots_polynomial_work_len`) in C, C#, Java, Python, Perl, Fortran, MATLAB and Octave, R and COBOL.
- New module `ricemath_roots::system`: `solve_system` and `solve_system_with_jacobian` find roots of 1 to 50 nonlinear equations (Powell dogleg with Broyden updates, no allocation).
- Each C archive has `lib/pkgconfig/ricemath_roots.pc` and a CMake package (`ricemath::roots`, `ricemath::roots_static`), so `pkg-config` and `find_package` give the flags. The archive folder can be moved.
- The NuGet package `RiceMath.Roots` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64, so a .NET user adds one package and installs no C library. The workflow `nuget.yml` builds it; only a `v*` tag publishes.
- WebAssembly can select a supplied SIMD128 module at run time. The npm package keeps one normal build because the pilot did not reach 1.2x; both builds give equal result bits.
- The C release has an archive for Windows on ARM64 (`ricemath-roots-capi-<version>-aarch64-pc-windows-msvc.zip`), with baseline replay.
- C downloads include fixed x86-64-v3 and x86-64-v4 archives for Linux and Windows, with replay status in the release notes. The normal archive remains recommended.

- The SIMD kernels for the batch functions need the opt-in `simd` feature. A default build uses plain scalar code and has no unsafe code.
- The C library has functions that give the details of an error: `rm_roots_error`, `rm_roots_error_f32` and the `rm_roots_<solver>_detail` functions.

## 0.2.0 (in preparation)

Version 0.2.0 is the same number in every package of this repository. Compared with 0.1.2 (the commit of the 0.1.2 release state), no public name or call changed or was removed.

### Rust 0.2.0

- Breaking changes: None.
- New in this release: the items under "Unreleased" above (opt-in `simd` feature, C error-detail functions).

### C library 0.2.0

- Breaking changes: None. `rm_roots_version()` returns "0.2.0".

### Python 0.2.0

- Breaking changes: None.

### JavaScript and TypeScript (WebAssembly) 0.2.0

- Breaking changes: None.

### Go 0.2.0

- Breaking changes: None. `roots.Version` is "0.2.0".

### Perl 0.2.0

- Breaking changes: None. `$Math::RiceMath::Roots::VERSION` is 'v0.2.0'.

### MATLAB and Octave 0.2.0

- Breaking changes: None.

### Excel 0.2.0

- Breaking changes: None. The manifest version is 0.2.0.0.

### Ada 0.2.0

- Breaking changes: None. `Ricemath_Roots.Version` is "0.2.0".

### R 0.2.0

- Breaking changes: None.

### Fortran 0.2.0

- Breaking changes: None.

### COBOL 0.2.0

- Breaking changes: None. COBOL has no package file with a version; its notes follow the other packages.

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
