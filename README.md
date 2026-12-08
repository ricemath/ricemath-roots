# ricemath-roots

This crate finds a root (a zero) of a real function of one variable.
It is for engineers and scientists who write Rust.
It contains bisection, Brent, TOMS 748, Chandrupatla, ITP and Ridders methods.
It also contains safeguarded Newton and Halley methods, and bracket expansion.

- `no_std`: disable the default `std` feature to use the crate without the standard library.
- No allocation: the library allocates nothing.
- No unsafe code in the default build.
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental operations use `libm`.

## Install

<<<<<<< HEAD
Last 10 merged tasks:
- None recorded.

In work now:
- `ROOTS-PYTHON-WHEEL-PYRMATHROOTS`

Last cycle close: none recorded.
<!-- factory-progress:end -->


One-dimensional root finding (zeros of real functions) in Rust for engineers and scientists, using bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, and safeguarded Newton and Halley methods.

## What you can compute

Browse the [how-to guide index and function map](docs/guide/index.md) to choose a root-finding function.

- [Find a root without derivatives](docs/guide/find-root-without-derivatives.md): bisection, Brent, TOMS 748, Chandrupatla, ITP and Ridders.
- [Find a root with derivatives](docs/guide/find-root-with-derivatives.md): Newton with a first derivative; Halley with first and second derivatives.
- [Expand an interval to bracket a root](docs/guide/expand-interval-to-bracket-root.md): find a sign change before solving.

## Install and find a root with Brent's method

The package is `ricemath-roots`, version 0.1.0. It is not published yet.
From a project beside this checkout, add this dependency to your `Cargo.toml`:

```toml
[dependencies]
ricemath-roots = { path = "../ricemath-roots" }
=======
```sh
cargo add ricemath-roots
>>>>>>> origin/dev-003
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-roots = "0.1"
```

For `no_std`, add `default-features = false` to the dependency entry.

## Example

This example finds the positive zero of `x² - 2` with Brent's method.
Here, `x` and `f(x)` are dimensionless.
The code is a function body that returns `Result`. The `?` operator returns solver errors.

```rust
use ricemath_roots::{Options, brent};

let f = |x: f64| x * x - 2.0;
let options = Options::<f64>::default();
let root = brent(f, 0.0, 2.0, &options)?;

assert!(root.bracket.0 <= root.root && root.root <= root.bracket.1);
assert!(root.value.abs() < 1e-10);

Ok::<(), ricemath_roots::Error<f64>>(())
```

The test `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs) runs this example.
`Root<T>` contains `root`, `value = f(root)`, the final `bracket`, `iterations`, `evaluations` and `stop`.
One closure call is one evaluation. A call that returns derivatives is also one evaluation.

## What you can calculate

The [how-to guide index and function map](docs/guide/index.md) helps you choose a function.

- [Find a root without derivatives](docs/guide/find-root-without-derivatives.md): bisection, Brent, TOMS 748, Chandrupatla, ITP and Ridders.
- [Find a root with derivatives](docs/guide/find-root-with-derivatives.md): Newton with a first derivative, and Halley with first and second derivatives.
- [Expand an interval to bracket a root](docs/guide/expand-interval-to-bracket-root.md): find a sign change before you solve.

## Functions

The table shows every free function that [src/lib.rs](src/lib.rs) exports.
All solvers return `Result<Root<T>, Error<T>>`. Expansion returns `Result<Bracket<T>, Error<T>>`.
U is the unit of `x` and V is the unit of `f(x)`. The crate assigns no physical units.
Root estimates and bracket ends have unit U. Function values have unit V.
For every solver, `Options.xtol` has unit U, `rtol` is dimensionless, and `max_iter` is a count.

| Function | Returns (units) | Main inputs (units) | Method and note |
|---|---|---|---|
| `bisect` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Bisection; halves a bracket with a sign change. |
| `brent` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Brent (1973), the `brentq` form; interpolation with bisection. |
| `toms748` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | TOMS Algorithm 748, Alefeld–Potra–Shi (1995); bracketed interpolation. |
| `chandrupatla` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Chandrupatla (1997); hybrid quadratic interpolation and bisection. |
| `itp` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Interpolate–truncate–project, Oliveira–Takahashi (2020). |
| `ridders` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Ridders (1979); exponential interpolation with a bracket safeguard. |
| `newton` | Root and bracket (U), value (V) | Closure `(f, f′)` (V, V/U); `a, b, x0` (U), options | Newton; refused derivative steps use bisection. |
| `halley` | Root and bracket (U), value (V) | Closure `(f, f′, f″)` (V, V/U, V/U²); `a, b, x0` (U), options | Halley; refused derivative steps use bisection. |
| `expand_bracket` | `lo, hi` (U), `f_lo, f_hi` (V), evaluation count | `f: U → V`, `a, b` (U), `factor` (dimensionless), `max_steps` (count) | Expands about the fixed centre; give the returned ends to a solver. |

## Inputs and errors

Give finite bracket ends in either order.
The endpoint signs must be opposite, or one endpoint must be a zero.
The function must be continuous on the bracket. The crate does not find a pole or a flat zone.
A solver finds one root. It does not find all roots.
Newton and Halley also need a finite `x0` in the closed bracket.
Their closures return `(f(x), f′(x))` and `(f(x), f′(x), f″(x))`.
A zero or non-finite derivative causes a bisection step. A non-finite function value is an error.

All functions use the root-level `Error<T>` type:

| Error variant | When it is returned |
|---|---|
| `InvalidInput { reason }` | Invalid options, non-finite bracket ends, or an invalid derivative start. Expansion also refuses a non-finite `factor`, `factor <= 1`, or overflow of expanded ends. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | The endpoints of a solver have equal nonzero signs, or expansion uses all `max_steps` without a zero or a sign change. |
| `NonFiniteValue { x, value }` | A function evaluation returns NaN or infinity. |
| `IterationLimit { best, bracket, iterations, evaluations }` | A solver uses all `Options.max_iter` before it can stop correctly. |

## Options and number types

`Options::default()` sets `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type, and `max_iter = 100`.
Both tolerances must be finite and not negative. `max_iter` must be 1 or more.
To change a field, change it after you make the default options.
The tolerance rule is `|hi - lo| <= xtol + rtol * |root|`.

- `Stop::ExactZero`: a calculated function value is exactly zero.
- `Stop::Tolerance`: the bracket meets the tolerance rule.
- `Stop::NoProgress`: the bracket ends are neighbouring floats.

The sealed `Float` trait supports `f32` and `f64`.
For `f32`, use `Options::<f32>::default()` and a closure that takes and returns `f32`.
The example above uses `f64`.
Transcendental operations go through `libm` through `Float`.

## Accuracy and validation

[The validation report](docs/validation-report.json) checks 204 f64 and 193 f32 rows for each derivative-free solver, for bisection and for expansion.
Newton and Halley each use 157 f64 and 147 f32 rows with derivatives.
Route O compares with 60-digit mpmath bisection.
Route X compares with SciPy 1.16.3 `brentq` and `toms748` on the functions of SciPy.
Route P checks the returned bracket, function value, stop rule and evaluation limits.
[The replay helper](tests/common/replay.rs) defines the tolerances.
Every reported error is in its replay tolerance.
This is fixture coverage. It is not an accuracy guarantee for all inputs.
The f32 fixtures calculate the functions in f64 and round to f32.
They omit 11 catalog problems because of rounded poles or overflow.

The table shows the measured closure evaluations for each solver, with the fixture rows in brackets.
The `validation_report` run makes these numbers, and the gate compares them with `docs/validation-report.json`.
These counts are not timing benchmarks. [docs/validation](docs/validation/README.md) has one page for each solver.

| Solver | f64 evaluations (rows) | f32 evaluations (rows) |
| --- | ---: | ---: |
| `bisect` | 9492 (204) | 6156 (193) |
| `brent` | 6233 (204) | 4445 (193) |
| `toms748` | 6017 (204) | 4311 (193) |
| `chandrupatla` | 4186 (204) | 3340 (193) |
| `itp` | 5467 (204) | 4128 (193) |
| `ridders` | 5701 (204) | 4251 (193) |
| `newton` | 5515 (157) | 3542 (147) |
| `halley` | 2616 (157) | 2711 (147) |
| `expand_bracket+bisect` | 7436 (204) | 5339 (193) |

The gate makes the report again and compares it. It also tests the default mode and the host `no_std` mode.
See [platform checks](docs/platforms.md) and the [release checklist](docs/release-checklist-0.1.md).

## Batch API and SIMD

`batch::bisect_batch` and `batch::chandrupatla_batch` solve many brackets in one call.
They take slices and fill slices. The callback calculates up to 64 lanes at one time.
Slices of different lengths return `BatchError::LengthMismatch`.
The results have the same bits as the scalar solvers.
The default build uses scalar kernels and forbids unsafe code.
To enable SIMD, use `cargo add ricemath-roots --features simd`. Only this opt-in feature has unsafe code.
With `simd`, the crate selects x86-64-v3 AVX2 at run time, or aarch64 NEON.
It uses scalar kernels on other targets, and in `no_std` without the target feature.
`RICEMATH_ROOTS_BATCH_KERNEL=scalar` forces the scalar kernel.
The [measured batch benchmarks](docs/benchmarks.md) give the timings and tell how to run them again.

## Other languages

<<<<<<< HEAD
- [C library](docs/c-api.md): `capi/` provides static and shared libraries with a C99 header, for both precisions.
- [Go port](docs/go.md): `go/` provides the solvers for `float32` and `float64`, using the Go standard library.
- [Ada port](docs/ada.md): `ada/` (Alire crate `ricemath_roots`) provides every solver in Ada 2022, generic over the float type.
- [JavaScript and WebAssembly](docs/wasm.md): `wasm/` and its `wasm/js/` wrapper provide the solvers for both precisions.
- [Python bindings](python/pyrmathroots/): `python/` provides bisection for both precisions through `ctypes` and the C library.
- [MATLAB/Octave functions](docs/matlab.md): `matlab/` (namespace `ricemath.roots`) calls every solver for both precisions through a MEX gateway over the C library.
- [Perl binding](docs/perl.md): `perl/` (dist `Math::RiceMath::Roots`) binds every solver for both precisions through FFI::Platypus and the C library.
=======
### Python
>>>>>>> origin/dev-003

The repository of this crate also contains a binding over the C library for Python (`pyrmroots`, with ctypes).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate, with a C99 header, for C.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for WebAssembly and JavaScript.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`float32` and `float64`, standard library only).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Roots`, with FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (namespace `ricemath.roots`).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

### Ada

The repository of this crate also contains a complete port for Ada 2022 (Alire crate `ricemath_roots`).
Status: complete, not yet published. See [docs/ada.md](docs/ada.md).

## Citations and licence

The authors of the crate recorded these read states in [spec/](spec/) and [PROVENANCE.md](PROVENANCE.md).
They do not say that the papers were read for this README.
`direct` means that the recorded author read the cited material. `via` names the intermediate source.
`none` means a classical method with no source text. A locator that is not recorded is `missing`.

| Source | Locator recorded by the crate | Read state |
|---|---|---|
| Classical bisection, Newton and Halley methods | `missing` | `none` ([bisection](spec/bisect.yaml), [Newton](spec/newton.yaml), [Halley](spec/halley.yaml)) |
| Brent (1973), *Algorithms for Minimization Without Derivatives* | ch. 3–4 | `via` SciPy 1.16.3 `brentq` references; book not read ([spec](spec/brent.yaml)) |
| Alefeld, Potra and Shi (1995), *Algorithm 748: Enclosing Zeros of Continuous Functions* | `missing` | `via` SciPy 1.16.3 `_tstutils.py` source list; paper not read ([spec](spec/toms748.yaml)) |
| Chandrupatla (1997), *A new hybrid quadratic/bisection algorithm for finding the zero of a nonlinear function without using derivatives* | `missing` | `via` SciPy 1.16.3 `_chandrupatla.py` references; paper not read ([spec](spec/chandrupatla.yaml)) |
| Oliveira and Takahashi (2020), the ITP method | `missing` | `via` the plan; paper not read ([spec](spec/itp.yaml)) |
| Ridders (1979), *A New Algorithm for Computing a Single Root of a Real Continuous Function* | `missing` | `via` SciPy 1.16.3 `ridder` references; paper not read ([spec](spec/ridders.yaml)) |
| SciPy 1.16.3 `brentq` behaviour | `_zeros_py.py`, `brentq` docstring | `direct` ([spec](spec/brent.yaml)) |
| SciPy 1.16.3 Newton and Halley behaviour | `_zeros_py.py`, `newton` and its Halley step | `direct` ([Newton spec](spec/newton.yaml), [Halley spec](spec/halley.yaml)) |
| SciPy 1.16.3 interval expansion behaviour | `_bracket.py`, signature and parameter text | `direct` ([spec](spec/expand_bracket.yaml)) |

SciPy 1.16.3 gives the test problem definitions and the cross-checks.
mpmath 1.3.0 gives the independent oracle. Both are BSD-3-Clause.
[PROVENANCE.md](PROVENANCE.md) records how they are used.
It also records the `libm` sources that were read directly for the Go port.

<<<<<<< HEAD
## Python

The package `pyrmathroots` in `python/` binds the C library with ctypes
(standard library only). It provides every solver in f64 and f32, replayed bit
for bit against the catalog. See [the Python guide](docs/python.md).

The PyPI package is `pyrmathroots` (`pip install pyrmathroots`, then `import pyrmathroots`); its platform wheels hold the C library.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
=======
Licence: **MIT OR Apache-2.0**, as [Cargo.toml](Cargo.toml) declares.
>>>>>>> origin/dev-003
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).
