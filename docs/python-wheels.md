# pyrmathroots wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
It uses maturin with the `abi3` setting for Python 3.11 and newer.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux` |
| macOS | x86_64 | `macos-15-intel` | `macosx` |
| macOS | arm64 | `macos-15` | `macosx` |
| Windows | x86_64 | `windows-2022` | `win_amd64` |

Each wheel has the Python tag `cp311-abi3`.
The workflow builds no `musllinux` wheel and no `py3-none` wheel.
The workflow sets `manylinux: auto` for Linux.
The workflow and `python/pyproject.toml` set no minimum glibc version and no minimum macOS version.
A local build on one Linux machine made the tag `cp311-abi3-manylinux_2_34_x86_64`.

## What is inside a wheel

A wheel holds these files in the folder `pyrmathroots`:

- the compiled pyo3 module `_native_pyo3.abi3.so` (`_native_pyo3.abi3.pyd` on Windows)
- the type stub `_native_pyo3.pyi` of the compiled module
- the package files `__init__.py`, `__init__.pyi` and `_errors.py`
- the `ctypes` layer: `_native.py` and `_solvers.py`
- the marker file `py.typed`

A wheel does not hold the C library `ricemath_roots_capi`.
The build setting `exclude = ["pyrmathroots/_lib/**"]` keeps it out.
The `ctypes` layer works in a wheel only if you set `RICEMATH_ROOTS_LIB`.
The folder `.dist-info` of the wheel also holds a software bill of materials file.

## Dependencies

The package has no runtime dependency.
The list `dependencies` in `python/pyproject.toml` is empty.
The build needs `maturin>=1.16,<2`.

## Source distribution

The workflow builds no source distribution.
It uploads only the wheels.
To build from source, read [python-install.md](python-install.md).

## How a release is made

A release starts when you push a tag `py-v<version>`.
The tag must match `version` in `python/pyproject.toml`.
The workflow builds the wheels, then the `publish` job uploads them to PyPI.
The job uses PyPI trusted publishing, so the workflow needs no token.
The steps are in [python-release.md](python-release.md).
