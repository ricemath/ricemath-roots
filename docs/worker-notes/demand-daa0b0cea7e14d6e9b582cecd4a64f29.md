# ROOTS-PYTHON-WHEEL-PYRMROOTS worker notes

Plan: rename python/ricemath_roots to python/pyrmroots, teach _native.load() the installed `_lib/` path,
add python/pyproject.toml + setup.py (cargo build in build_py, platform wheel), a gate step that builds,
installs and replays the wheel, a cibuildwheel workflow, and doc lines.
Why: owner decision 2026-12-07, the installed package must find its C library.

- setuptools 78.1.1 and wheel 0.46.3 are installed, so the gate step can run (not SKIPPED).
- Replay test needs the `catalog` feature symbols and the catalog TSV; plan: setup.py honours an optional
  PYRMROOTS_CARGO_FEATURES env var; the gate sets it to `catalog` for its test wheel.
- Renamed package, edited imports, loader order, pyproject/setup.py, gate step, workflow, docs. ruff clean.
- `pip wheel` failed first: cargo not on PATH outside gate.sh; setup.py now falls back to ~/.cargo/bin/cargo.
- `pip wheel --no-deps --no-build-isolation --no-index` now gives pyrmroots-0.1.0-py3-none-linux_x86_64.whl
  with pyrmroots/_lib/libricemath_roots_capi.so (checked with `python3 -m zipfile -l`).
- Not run here: tools/gate.sh (the session permission layer refused the call). The launcher gate must prove it.
- Open: wheels.yml pins cibuildwheel by version (2.23.3), not by commit: no commit hash could be verified offline.
- Not changed (outside the file set): docs/sverif/*.md still name python/ricemath_roots.
