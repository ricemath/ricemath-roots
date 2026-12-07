# ROOTS-PYTHON-WHEEL-PYRMROOTS worker notes

Plan: rename python/ricemath_roots to python/pyrmroots, teach _native.load() the installed `_lib/` path,
add python/pyproject.toml + setup.py (cargo build in build_py, platform wheel), a gate step that builds,
installs and replays the wheel, a cibuildwheel workflow, and doc lines.
Why: owner decision 2026-12-07, the installed package must find its C library.

- setuptools 78.1.1 and wheel 0.46.3 are installed, so the gate step can run (not SKIPPED).
- Replay test needs the `catalog` feature symbols and the catalog TSV; plan: setup.py honours an optional
  PYRMROOTS_CARGO_FEATURES env var; the gate sets it to `catalog` for its test wheel.
