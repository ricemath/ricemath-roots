# Python

## Install

```sh
pip install pyrmathroots
```

The PyPI package `pyrmathroots` needs Python 3.11 or newer. Its abi3 wheels are
built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64
- Windows x86_64

Each wheel holds the compiled pyo3 module `pyrmathroots._native_pyo3`. There is
no runtime dependency.

```python
import pyrmathroots
```

To build from source, get a checkout, a Rust toolchain and maturin. Run these
commands from the repository root:

```sh
(cd python && maturin build --release --locked --out ../wheelhouse)
python -m pip install --no-deps --no-index --find-links wheelhouse pyrmathroots
```

The build makes a wheel `pyrmathroots-0.2.0-cp311-abi3-<platform>.whl`. Its Rust
crate is `python/pyo3/`. The workflow `.github/workflows/wheels.yml` builds the
wheels with maturin-action and keeps them as a workflow artifact.

The wheel uses the compiled module: `import pyrmathroots` takes its names from
`pyrmathroots._native_pyo3` when that module is present, and `pyrmathroots.BACKEND` is
`"pyo3"`. The ctypes layer remains in the package for a self-built C library: it
is in use when the compiled module is absent (a source checkout) or when
`PYRMATHROOTS_BACKEND=ctypes` is set. Both layers have the same names, parameters
and error classes. The ctypes layer searches the C library in this order:
`RICEMATH_ROOTS_LIB`, then `_lib/` next to `pyrmathroots/_native.py`, then
`target/release/` of the repository.

## Why ctypes

The package binds the existing [C library](c-api.md) with Python's standard
library `ctypes`: no new crate, an offline locked build, and no Python runtime
dependency. The plan's PyO3 route remains possible later.

## Setup

Run from the repository root:

```sh
cargo build --release -p ricemath-roots-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. The default library is
`target/release/libricemath_roots_capi.so` on Linux, the corresponding `.dylib`
on macOS, or `ricemath_roots_capi.dll` on Windows. Set `RICEMATH_ROOTS_LIB`
before import to select another shared library:

```sh
PYTHONPATH=python RICEMATH_ROOTS_LIB=/path/to/libricemath_roots_capi.so python3 python/examples/example.py
```

The package uses only the standard library. Developer tests use pytest and
source checks use ruff; neither is needed to call a solver.

## Systems of equations

`solve_system(f, x0, options=None)` finds `x` with `F(x) = 0` for `n` equations in `n` unknowns (1 to 50). `f(x)` takes a tuple of `n` numbers and returns `n` residuals, or `None` to refuse the point. `solve_system_with_jacobian(f, jac, x0, options=None)` also takes `jac(x)`, which returns `n` rows of `n` slopes. The `_f32` twins use f32. `default_system_options()` gives `SystemOptions(f_tol, x_tol, max_evals, scale, step)`. The result is `SystemRoot` with `x`, `f`, `stop`, `residual`, `iterations`, `evaluations`, `jacobian_evaluations` and `condition`. A refused point, a bad `n` or a bad option raises `InvalidInputError`. A NaN or infinite residual raises `NonFiniteValueError`. An exception in your callback is kept and raised again after the C call returns; it never crosses the C call. These functions use ctypes also when the compiled module (pyo3) is active, because the compiled module does not have them yet.

```python
import pyrmathroots as r
root = r.solve_system(lambda x: [x[0] ** 2 + x[1] ** 2 - 4, x[0] * x[1] - 1], [2.0, 0.5])
print(round(root.x[0], 6), round(root.x[1], 6))
```

## API

Import as `import pyrmathroots as r`. Unsuffixed functions use f64. Their
`_f32` twins round inputs, options and callback outputs to f32; returned values
are still Python floats. Every public function and its C entry point follows.

| Python f64 | Python f32 | C f64 / C f32 |
|---|---|---|
| `bisect` | `bisect_f32` | `rm_roots_bisect_detail` / `rm_roots_bisect_detail_f32` |
| `brent` | `brent_f32` | `rm_roots_brent_detail` / `rm_roots_brent_detail_f32` |
| `toms748` | `toms748_f32` | `rm_roots_toms748_detail` / `rm_roots_toms748_detail_f32` |
| `chandrupatla` | `chandrupatla_f32` | `rm_roots_chandrupatla_detail` / `rm_roots_chandrupatla_detail_f32` |
| `itp` | `itp_f32` | `rm_roots_itp_detail` / `rm_roots_itp_detail_f32` |
| `ridders` | `ridders_f32` | `rm_roots_ridders_detail` / `rm_roots_ridders_detail_f32` |
| `newton` | `newton_f32` | `rm_roots_newton_detail` / `rm_roots_newton_detail_f32` |
| `halley` | `halley_f32` | `rm_roots_halley_detail` / `rm_roots_halley_detail_f32` |
| `expand_bracket` | `expand_bracket_f32` | `rm_roots_expand_bracket_detail` / `rm_roots_expand_bracket_detail_f32` |
| `default_options` | `default_options_f32` | `rm_roots_options_default` / `rm_roots_options_default_f32` |

Bracketing solvers take `(f, a, b, options=None)` and return `Root`. Newton and
Halley take `(f, a, b, x0, options=None)`, where `x0` is inside the bracket.
Endpoints may be in either order. A sign change or an endpoint zero is needed;
continuity and absence of poles are the caller's responsibility.

`expand_bracket(f, a, b, factor=2.0, max_steps=60)` returns `Bracket`, expanding
about the centre with `factor > 1`. `max_iter` and `max_steps` must fit uint32;
`max_iter` must be positive. One callback invocation is one evaluation, including
a callback that returns derivatives.

These types and exceptions complete `__all__`:

| Public name | Fields or meaning |
|---|---|
| `Options` | Frozen dataclass: `xtol`, `rtol`, `max_iter`; all constructor arguments required |
| `Root` | Frozen dataclass: `root`, `value`, `lo`, `hi`, `iterations`, `evaluations`, `stop` |
| `Bracket` | Frozen dataclass: `lo`, `hi`, `f_lo`, `f_hi`, `evaluations` |
| `Stop` | IntEnum: `NONE=0`, `EXACT_ZERO=1`, `TOLERANCE=2`, `NO_PROGRESS=3` |
| `RootsError` | Base solver exception: `status` and `status_name` |
| `NoSignChangeError` | Status 1; `lo`, `hi`, `f_lo`, `f_hi` |
| `NonFiniteValueError` | Status 2; `x`, `value` |
| `InvalidInputError` | Status 3; `reason` |
| `IterationLimitError` | Status 4; `best`, `lo`, `hi`, `iterations`, `evaluations` |
| `LibraryNotFoundError` | `OSError` subclass on import if loading fails; message names configured and default paths, original error in `__cause__` |

Use `default_options()` or `default_options_f32()` for native defaults:
`xtol=2e-12` rounded to the type, `rtol=4*EPSILON` of that type, and
`max_iter=100`. Construct a new `Options` to change them. Tolerance termination
uses bracket width `<= xtol + rtol * abs(root)`. `Root.value` is the computed
function value. `NO_PROGRESS` means adjacent floating-point endpoints. Failed
calls raise exceptions; iteration-limit fields describe a partial estimate,
not a successful `Root`. Other native failures use `RootsError` with status
and name. `r.__version__` is the core version string.

## Callbacks

A scalar callback returns a real number. Newton requires `(value, d1)` and
Halley `(value, d1, d2)`, as tuples. Wrong shapes or non-real elements raise
`TypeError`. A NaN or infinite function value raises `NonFiniteValueError`;
nonfinite derivatives trigger a safeguarded bisection step.

The wrapper saves the first callback exception for that call and re-raises the
same exception object when C returns. It returns NaN for scalar callback failures;
derivative output slots retain their native NaN defaults on failure.
Nested and concurrent calls have separate exception state.

The C library has no global state. Calls on separate data may run at the same
time. ctypes releases the Python lock during a C call and takes it again for a
Python callback. Native catalog callbacks therefore run without that lock;
Python callbacks still use it. Keep shared callback data safe for the calling
threads. `python/tests/test_threads.py` runs the catalog four times through
eight threads, compares with serial bits, and checks that an exception in one
thread reaches only that call.

## Equal bits

`python/tests/test_replay.py` replays the catalog exported by the Rust core.
Native catalog callbacks use the core's functions through the test-only C
`catalog` feature. Both f64 and f32 cover every solver and bracket expansion.
The replay checks float bits, counts, stop codes and error statuses, including
iteration-limit estimates and brackets. Python callbacks additionally replay
the arithmetic families whose evaluation order matches the core, including
derivatives where available. Fixtures and their independent oracle routes are
unchanged.

Python's `math` functions may differ in the last bit from the Rust core's
`libm`. A Python callback using them can therefore produce different bits from
the Rust tests. The native catalog replay avoids this difference. For f32,
Python arithmetic callbacks evaluate in f64 and round their outputs to f32,
matching the catalog convention; this can differ from arithmetic performed
entirely in f32 by a C callback.

## pyo3 package

The pyo3 crate lives in `python/pyo3/`. Its module is `pyrmathroots._native_pyo3`.
It has its own `Cargo.lock` and is not in the workspace. Build it with:

```sh
cd python && maturin build --offline --release --locked
```

The wheel is an abi3 wheel for Python 3.11 and newer. The package has the same
function names, parameters and exception classes as the ctypes package. The
batch functions `bisect_batch` and `chandrupatla_batch` (and their `_f32`
forms) take the buffer protocol: format `d` for f64, `f` for f32 and `i` for
the status output. numpy arrays work through it; numpy is not needed.

Equal bits: `python/pyo3/tests/test_replay.py` replays the catalog lines of the
Rust core through the pyo3 solvers. The Python callable calls the catalog
callback of the C library through ctypes, so the function values are the Rust
`libm` bits. Status, root, value, bracket, counts and stop codes equal the
recorded bit patterns, and one `bisect_batch` and one `chandrupatla_batch` call
with all catalog problems as lanes give the recorded roots and statuses.

`python/pyo3/bench/overhead.py` measures the call overhead of both packages.
The numbers vary per machine and the gate does not compare them. Run it
without `--quick` to print the table and the `Machine:` line for your machine.

Measured without `--quick` (the last row compares a pyo3 loop with a pyo3
batch call, each processing 10 000 lanes):

| function | ctypes ns/call | pyo3 ns/call | ratio |
|---|---|---|---|
| bisect | 208430 | 12411 | 16.79 |
| brent | 104101 | 7266 | 14.33 |
| expand_bracket | 32217 | 2381 | 13.53 |
| bisect x10000 (loop vs batch) | 206175263 | 154081339 | 1.34 |

Machine: x86_64, Python 3.14.4, batch kernel x86-64-v3 avx2

## Real roots of an integer polynomial

`pyrmathroots` has `count_real_roots`, `count_positive_roots`, `count_negative_roots`, `sign_changes`, `has_multiple_root`, `root_bound`, `count_real_roots_rational`, `count_real_roots_in`, `count_real_roots_in_rational`, `isolate_real_roots`, `refine_real_roots` and `real_roots`. They use ctypes over the C library with both backends. The plain call comes first: `count_real_roots(c)` and `real_roots(c)`.

- **Inputs:** `c` is a list of `int`, constant term first, degree at most 30. Interval ends are `(numerator, denominator)` pairs. The unit of `c[i]` is the unit of `p` divided by the unit of `x` to the power `i`.
- **Result:** `int` counts, a `float` bound, a list of `(lo, hi)` intervals in the unit of `x`, or a list of `(root, width)`.
- **Errors:** `InvalidInputError` for degree above 30, an empty polynomial or a zero denominator. `OverflowError` when the exact arithmetic does not fit (status 8 of the C library) or an `int` does not fit in 64 bits.
- Not offered: `sturm_sequence` and `square_free_part` (the results are 128-bit integers, which the C ABI does not carry). The pyo3 module has none of these functions; the ctypes functions work with both.

```python
import pyrmathroots as r
print(r.count_real_roots([1, -3, 0, 1]))
print([round(x, 6) for x, _ in r.real_roots([1, -3, 0, 1])])
```

```text
3
[-1.879385, 0.347296, 1.532089]
```

The tests `python/tests/test_sturm.py` replay `tests/fixtures_sturm/sturm.tsv`.

## Example

The complete program is [python/examples/example.py](../python/examples/example.py).
It solves `x*x*x - 2*x - 5` on `[2, 3]` with `brent` and `itp_f32`, then
`cos(x) - x` on `[0, 1]` with `newton`, derivative `-sin(x) - 1` and `x0=0.5`.
It catches `NoSignChangeError` for `x*x + 1` on `[-1, 1]` and
`InvalidInputError` for `max_iter=0`. Run it with the Setup command above.
The gate runs this program and compares its output exactly with this block:

<!-- expected output of python/examples/example.py -->
```text
brent: root=2.09455148154275 evaluations=19 stop=2
itp_f32: root=2.09455 evaluations=8 stop=2
newton: root=0.739085133215161 evaluations=21 stop=1
bisect: status=1 (no_sign_change) f(lo)=2 f(hi)=2
bisect: status=3 (invalid_input) reason=max_iter must be at least 1
```
