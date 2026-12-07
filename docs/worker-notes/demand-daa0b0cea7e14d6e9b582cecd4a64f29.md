# Worker notes: ROOTS-PYTHON-WHEEL-PYRMROOTS (post-check fixes)

Plan: fix the author post-check findings on the committed pyrmroots work.
- Drop the unused `noqa: S603` comments (RUF100) in setup.py and tests/wheel_replay.py.
- Fix the pyright errors: `methods.update` in _native.py, the bdist_wheel base class in setup.py.
- Answer the vulture findings (public solver names in _solvers.py, has_ext_modules) without new bloat.
- Run ruff, pyright, vulture, then tools/gate.sh.
