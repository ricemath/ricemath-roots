# ricemath-roots

One-dimensional root finding in Rust for `f32` and `f64`: bisection, Brent, TOMS 748,
Chandrupatla, ITP, Ridders, Newton and Halley with a bracket safeguard, and interval
expansion. Solvers return the root, its function value, final bracket, iteration and
closure evaluation counts, and stopping reason, or a typed error.

Version 0.1.0 is prepared for the owner's first release; nothing is published.
`publish = false` remains set. The Rust library allocates nothing and forbids unsafe code.
The C library in `capi/` uses `unsafe` only at the C boundary.
Disable the default `std` feature for `no_std`. Transcendental operations use `libm`
through the sealed `Float` trait for reproducible floating-point results.

## Usage

Each example finds the positive root of `x² - 2`. Bracket ends may be in either order.
`Options::default()` uses `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type, and
`max_iter = 100`. Change the public option fields to set other tolerances or limits.

Bisection:

```rust
use ricemath_roots::{bisect, Options};
let root = bisect(|x: f64| x * x - 2.0, 0.0, 2.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

Brent:

```rust
use ricemath_roots::{brent, Options};
let root = brent(|x: f64| x * x - 2.0, 0.0, 2.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

TOMS 748:

```rust
use ricemath_roots::{toms748, Options};
let root = toms748(|x: f64| x * x - 2.0, 0.0, 2.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

Chandrupatla:

```rust
use ricemath_roots::{chandrupatla, Options};
let root = chandrupatla(|x: f64| x * x - 2.0, 0.0, 2.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

ITP:

```rust
use ricemath_roots::{itp, Options};
let root = itp(|x: f64| x * x - 2.0, 0.0, 2.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

Ridders (using `f32`):

```rust
use ricemath_roots::{ridders, Options};
let root = ridders(|x: f32| x * x - 2.0, 0.0, 2.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-5);
```

Newton takes a closure returning `(value, first_derivative)` and an initial point
inside the bracket:

```rust
use ricemath_roots::{newton, Options};
let root = newton(|x: f64| (x * x - 2.0, 2.0 * x),
                  0.0, 2.0, 1.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

Halley also requires the second derivative:

```rust
use ricemath_roots::{halley, Options};
let root = halley(|x: f64| (x * x - 2.0, 2.0 * x, 2.0),
                  0.0, 2.0, 1.0, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

Interval expansion grows about the initial centre by a factor greater than one.
It returns a bracket; pass that bracket to a solver to find a root:

```rust
use ricemath_roots::{expand_bracket, bisect, Options};
let f = |x: f64| x * x - 2.0;
let bracket = expand_bracket(f, 1.0, 1.1, 2.0, 10).unwrap();
let root = bisect(f, bracket.lo, bracket.hi, &Options::default()).unwrap();
assert!((root.root * root.root - 2.0).abs() < 1e-10);
```

## Validation and measured evaluations

The committed [validation report](docs/validation-report.json) is regenerated and
compared byte for byte by `tools/gate.sh`. It checks route O (60-digit mpmath
bisection), route X (SciPy 1.16.3 `brentq` and `toms748`), and route P (returned
bracket, function value, stopping rule, and evaluation bounds). All checked errors
are within their replay tolerances; the report pairs each largest absolute error
with its row and tolerance. These are numerical checks, not a proof for all inputs.

Totals below are closure evaluations over the committed fixture rows, including
initial endpoint evaluations. They are not timing benchmarks. A derivative closure
call counts once even though it returns multiple values.

| Solver | f64 rows | f64 evaluations | f32 rows | f32 evaluations |
|---|---:|---:|---:|---:|
| `bisect` | 204 | 9492 | 193 | 6156 |
| `brent` | 204 | 6233 | 193 | 4445 |
| `toms748` | 204 | 6017 | 193 | 4311 |
| `chandrupatla` | 204 | 4186 | 193 | 3340 |
| `itp` | 204 | 5467 | 193 | 4128 |
| `ridders` | 204 | 5701 | 193 | 4251 |
| `newton` | 157 | 5515 | 147 | 3542 |
| `halley` | 157 | 2616 | 147 | 2711 |
| `expand_bracket+bisect` | 204 | 7436 | 193 | 5339 |

Bisection's baseline is 9492 evaluations for f64 and 6156 for f32. The catalog has
204 fixed problems; f32 fixtures omit 11 problems whose brackets round to poles or
whose values overflow. f32 functions are evaluated in f64 and rounded to f32.
Newton and Halley use only the 157 f64 / 147 f32 rows with catalog derivatives;
their totals therefore cover fewer rows than the full bisection baseline.
`expand_bracket+bisect` measures the combined helper and bisection calls using the
report's interior seeds; it uses different starting brackets from baseline bisection.

## Limitations

Release 0.1 handles one dimension only: no polynomial root enumeration, systems of
equations, or complex roots. A solver finds one root in a bracket with a sign
change (or accepts an endpoint zero); it does not enumerate all roots. Continuity
is the caller's responsibility. A flat zone or a pole inside a bracket is not
detected. Non-finite function values are errors. Newton and Halley retain a bracket
and replace unsuitable derivative steps with bisection.

The gate checks default and host `no_std` modes, formatting, linting, documentation,
fixtures, specifications, and the report. The declared MSRV is Rust 1.85; a build
with that exact toolchain and a cross-platform matrix remain owner release checks.
The embedded target check is skipped when `thumbv7em-none-eabihf` is unavailable.
See the [release checklist](docs/release-checklist-0.1.md) for dry-run results.

## C library

The `capi/` crate provides static and shared C libraries and a C99 header for all
solvers in both precisions. See [docs/c-api.md](docs/c-api.md) for build and link
commands, API rules, and an example checked by the gate.

A pure Go port of every solver is in `go/` (package `roots`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The `wasm/` module and `wasm/js/` JavaScript wrapper expose all solvers in both
precisions. See [docs/wasm.md](docs/wasm.md) for build commands, API rules, and a
Node example checked by the gate. The JavaScript wrapper is not published.

## Licence

MIT OR Apache-2.0. See [NOTICE](NOTICE) and [PROVENANCE.md](PROVENANCE.md) for
third-party material used to design and validate the crate.
Development cycle dev-002 started 2026-11-30 (standing pull request dev-002 to main).

Development cycle 3 (dev-003) starts from the dev-002 close-out (5dffefdcacb4).
