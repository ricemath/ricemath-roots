Plan: define Stop IntEnum once in python (_stop.py); wrap pyo3 results so .stop is a member; add test running README examples on pyo3.
- 2026-12-24T05:11:44Z launcher: no commit for 60 s; 193 s elapsed. Files changed so far: docs/worker-notes/demand-29a8c2b7aaea4544a856e8f089cdfea2.md, python/pyo3/src/lib.rs, python/pyo3/src/types.rs, python/pyo3/tests/test_stop_enum.py, python/pyrmathroots/_native_pyo3.pyi, python/pyrmathroots/_solvers.py, python/pyrmathroots/_stop.py.
done: Stop in _stop.py, pyo3 returns it, repr added, tests added; ran pyo3+ctypes tests green; committing
