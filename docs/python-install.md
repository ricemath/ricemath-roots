# Install pyrmathroots

## Install from PyPI

```sh
pip install pyrmathroots
```

The package needs Python 3.11 or newer.
The package has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One abi3 wheel works with Python 3.11 and with all later Python versions.
The list of wheels is in [python-wheels.md](python-wheels.md).

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathroots
```

On Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathroots
```

## Check the installation

Run this program.
It finds the positive zero of `x*x - 2` with `brent`.
It also shows which backend the package uses.

```python
import pyrmathroots as r

result = r.brent(lambda x: x * x - 2.0, 0.0, 2.0)
print(f"{result.root:.12f}")
print(r.BACKEND)
```

The first line of the output is `1.414213562373`.
The second line is `pyo3` when you use a wheel.

## Build from source

Build from source when no wheel matches your platform.
You need a checkout of the repository, the Rust toolchain and maturin.
The file `rust-toolchain.toml` sets the Rust channel to `stable`.
The build file `python/pyproject.toml` needs `maturin>=1.16,<2`.

Run these commands from the repository root:

```sh
(cd python && maturin build --offline --locked --release -j 2 -i python3 -o ../wheelhouse)
pip install --no-deps --no-index --find-links wheelhouse pyrmathroots
```

The first command is the build command of the repository gate.
The gate also sets `CARGO_TARGET_DIR` to a folder of its own.
The option `--offline` tells cargo to use only the sources in its local cache.
The build makes a file `pyrmathroots-0.1.0-cp311-abi3-<platform>.whl` in `wheelhouse`.

## Use a self-built C library

The package has a second layer that uses `ctypes`.
The package uses this layer when the compiled module is absent.
It also uses this layer when the environment variable `PYRMATHROOTS_BACKEND` is `ctypes`.
This layer needs the C library `ricemath_roots_capi`.

Set the environment variable `RICEMATH_ROOTS_LIB` to the path of your self-built C library.
Set it before you import the package.
Build the C library from the repository root with this command:

```sh
cargo build --release -p ricemath-roots-capi
```

The library is `target/release/libricemath_roots_capi.so` on Linux.
It is the `.dylib` file on macOS and `ricemath_roots_capi.dll` on Windows.

If `RICEMATH_ROOTS_LIB` is not set, the layer looks in two places.
First it looks in the folder `_lib` next to `pyrmathroots/_native.py`.
Then it looks in `target/release/` of the repository.

## Error when no library is found

The `ctypes` layer raises `LibraryNotFoundError` when you import the package.
`LibraryNotFoundError` is a subclass of `OSError`.
The message shows the value of `RICEMATH_ROOTS_LIB` and the two other paths that it tried.
The original error is in `__cause__`.
The compiled module needs no C library, so a wheel does not raise this error.

## Uninstall

```sh
pip uninstall pyrmathroots
```
