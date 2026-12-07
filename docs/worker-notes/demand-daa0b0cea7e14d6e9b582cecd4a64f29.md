# Worker notes: ROOTS-PYTHON-WHEEL-PYRMROOTS (post-check fixes)

Plan: fix the author post-check findings on the committed pyrmroots work.
- Drop the unused `noqa: S603` comments (RUF100) in setup.py and tests/wheel_replay.py.
- Fix the pyright errors: `methods.update` in _native.py, the bdist_wheel base class in setup.py.
- Answer the vulture findings (public solver names in _solvers.py, has_ext_modules) without new bloat.
- Run ruff, pyright, vulture, then tools/gate.sh.
- 2026-12-07T19:25:32Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-daa0b0cea7e14d6e9b582cecd4a64f29.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/tests/test_bisect.py, python/pyo3/tests/test_solvers.py, python/pyproject.toml, python/pyrmroots/__init__.py.
- 2026-12-07T19:26:33Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-daa0b0cea7e14d6e9b582cecd4a64f29.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/tests/test_bisect.py, python/pyo3/tests/test_solvers.py, python/pyproject.toml, python/pyrmroots/__init__.py.
- 2026-12-07T19:27:33Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-daa0b0cea7e14d6e9b582cecd4a64f29.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/tests/test_bisect.py, python/pyo3/tests/test_solvers.py, python/pyproject.toml, python/pyrmroots/__init__.py.
- 2026-12-07T19:28:33Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-daa0b0cea7e14d6e9b582cecd4a64f29.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyo3/bench/overhead.py, python/pyo3/tests/test_bisect.py, python/pyo3/tests/test_solvers.py, python/pyproject.toml, python/pyrmroots/__init__.py.
