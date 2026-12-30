# pyrmathroots: notes for Python users

## Number types

Give `int` or `float` for the interval ends, `x0` and the options.
The functions without a suffix calculate in f64.
The functions with the suffix `_f32` round inputs, options and function results to f32.
Every returned number is a Python `float`, except the counts, which are `int`.
An f32 callback gets its argument as a Python `float`.

```python
import pyrmathroots as r

print(r.brent(lambda x: x * x - 2.0, 0, 2).root)
print(r.brent_f32(lambda x: x * x - 2.0, 0, 2).root)
```

The first line prints `1.4142135623731575`.
The second line prints a value with about 7 digits.

## Sequences and buffers

The solvers take scalar numbers only.
A `list` or a `str` in place of a number raises `TypeError`.
The compiled module has four batch functions: `bisect_batch`, `chandrupatla_batch` and their `_f32` forms.
They are in `pyrmathroots._native_pyo3`, not in `pyrmathroots`.
They take buffers (`array.array` or NumPy) and write into the output buffers.
Use the format `d` for f64, `f` for f32 and `i` for the status output.
NumPy is not needed.

```python
# not run
import array

from pyrmathroots import _native_pyo3 as native

a = array.array("d", [0.0, 0.0])
b = array.array("d", [2.0, 3.0])
roots = array.array("d", [0.0, 0.0])
status = array.array("i", [0, 0])
native.bisect_batch(lambda first, xs: [x * x - 2.0 for x in xs], a, b, roots, status)
print(roots, status)
```

The callback of a batch function gets `(first, xs)` and returns a list of values with the same length as `xs`.
A length that does not match raises `LengthMismatchError`, a subclass of `ValueError`.

## NaN and infinity

A function value of NaN or infinity raises `NonFiniteValueError`.
The error has the fields `x` and `value`.
An interval end that is not finite raises `InvalidInputError`.
A derivative that is not finite makes `newton` and `halley` take a safeguarded bisection step.

```python
import math

import pyrmathroots as r

try:
    r.brent(lambda x: math.nan, 0.0, 2.0)
except r.NonFiniteValueError as error:
    print(error.status_name)
```

## Exceptions

All solver errors are subclasses of `RootsError`.
Each error has the fields `status` and `status_name`.
The status numbers are the C status codes of the C library.

| Exception | Status | Status name |
|---|---|---|
| `NoSignChangeError` | 1 | `no_sign_change` |
| `NonFiniteValueError` | 2 | `non_finite_value` |
| `InvalidInputError` | 3 | `invalid_input` |
| `IterationLimitError` | 4 | `iteration_limit` |

They map to the variants `NoSignChange`, `NonFiniteValue`, `InvalidInput` and `IterationLimit` of the Rust `Error`.
`IterationLimitError` has the fields `best`, `lo`, `hi`, `iterations` and `evaluations`.
An exception that your own function raises goes back to your code unchanged.
A function result that is not a real number raises `TypeError`.

```python
import pyrmathroots as r

try:
    r.brent(lambda x: x * x + 1.0, 0.0, 2.0)
except r.NoSignChangeError as error:
    print(error.status, error.status_name, error.f_lo, error.f_hi)
```

## Keyword arguments and defaults

Every solver takes `options` as its last argument, and the default is `None`.
`None` selects the default options.
`newton` and `halley` take `x0` before `options`.
`expand_bracket` has `factor=2.0` and `max_steps=60`.
An unknown keyword raises `TypeError`.
The class `Options` needs all three arguments: `xtol`, `rtol` and `max_iter`.
Use `default_options()` or `default_options_f32()` to read the defaults.

```python
import pyrmathroots as r

defaults = r.default_options()
options = r.Options(1e-6, defaults.rtol, defaults.max_iter)
print(r.brent(lambda x: x * x - 2.0, 0.0, 2.0, options=options).iterations)
```

## Derivatives

`newton` needs a function that returns the tuple `(value, d1)`.
`halley` needs a function that returns the tuple `(value, d1, d2)`.
A list in place of the tuple raises `TypeError`.
Put `x0` inside the interval.

```python
import pyrmathroots as r

print(r.newton(lambda x: (x * x - 2.0, 2.0 * x), 0.0, 2.0, 1.0).root)
```

## Threads and the GIL

The pyo3 code does not release the GIL while a solver runs.
Your Python function needs the GIL, so it runs under the GIL in any case.
The `ctypes` layer releases the Python lock during a C call.
It takes the lock again for each call of your function.
Calls on separate data from separate threads give the same results as serial calls.
The test `python/tests/test_threads.py` runs eight threads and checks this.
An exception in one thread reaches only the call that caused it.

## The backend in use

The package has two layers with the same names, parameters and exception classes.
The compiled pyo3 module is used when it is present.
The `ctypes` layer is used when the module is absent.
It is also used when `PYRMATHROOTS_BACKEND` is `ctypes`.
`pyrmathroots.BACKEND` is `"pyo3"` or `"ctypes"`.

```python
import pyrmathroots

print(pyrmathroots.BACKEND)
```

The `ctypes` layer needs the C library.
Read [python-install.md](python-install.md) for `RICEMATH_ROOTS_LIB`.

## Differences from the Rust API

The Rust functions are generic over `f32` and `f64`.
Python has a separate function with the suffix `_f32` for f32.
A Rust solver takes `&Options` and returns `Result<Root<T>, Error<T>>`.
A Python solver takes `options=None` and returns `Root`, or raises an exception.
The Rust `Root` has the field `bracket`, a tuple `(lo, hi)`.
The Python `Root` has the two fields `lo` and `hi`.
`Root.stop` is a `Stop` value: `NONE`, `EXACT_ZERO`, `TOLERANCE` or `NO_PROGRESS`.
The interval ends can be in either order.

## Source package and free-threaded Python

The source package holds the Rust sources, and `pip` builds the pyo3 module from them with no built C library.
The module links the C API crate as a Rust library, and `python/pyo3/src/keep.rs` (made by `tools/gen_keep.py`) keeps the C exports in the module file, so the `ctypes` layer loads that file as its last step.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, which turns off `abi3` and declares the module as safe without the GIL (Python 3.14t only).

## Pilot: source package with no internet

Steps to repeat this for another library:

1. `build_sdist.sh` runs `maturin sdist`, then `cargo vendor --locked --versioned-dirs` on the crate manifest (add `--offline` unless `CARGO_NET_OFFLINE=false`).
2. Put `.cargo/config.toml` at the package root. cargo reads it when pip builds the unpacked folder. The `directory` path is relative to the folder that holds `.cargo`.
3. Pack the archive again with sorted names, mtime 0, user id 0 and gzip time 0. Two runs then give the same file.
4. Stop when the archive is over 20 MB, and print the largest crate. Here it is about 3.7 MB.
5. `sdist_install_check.sh` installs with an empty `CARGO_HOME`, `CARGO_NET_OFFLINE=true` and a PATH of rustc, cargo, maturin and cc only. It fails when cargo asks for a registry.
6. Name the artifact `wheels-sdist` and make the publish job need the `sdist` job, so the publish job takes it with the wheels.
7. If the maturin Python module is not installed, `--no-build-isolation` cannot run. The script then builds a wheel with the `maturin` program.
