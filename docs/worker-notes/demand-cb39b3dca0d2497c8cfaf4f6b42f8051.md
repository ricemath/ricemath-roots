Review finding: gate fails on gnatformat --check of ada/src/ricemath_roots.ads.
Plan: rewrite the Newton, Halley, Expand_Bracket declarations and `is separate` lines in gnatformat style.
Done: edited the spec (posts as plain expressions like Bisect). gnatformat and gate could not be run (approval needed), so the format is unverified.
- 2026-12-04T03:48:12Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: ada/src/ricemath_roots.ads, docs/worker-notes/demand-cb39b3dca0d2497c8cfaf4f6b42f8051.md, python/pyo3/ricemath_roots_pyo3.pyi, python/pyo3/src/batch.rs, python/pyo3/src/errors.rs, python/pyo3/src/lib.rs, python/pyo3/src/solvers.rs, python/pyo3/src/types.rs, python/pyo3/tests/test_batch.py, python/pyo3/tests/test_solvers.py.
