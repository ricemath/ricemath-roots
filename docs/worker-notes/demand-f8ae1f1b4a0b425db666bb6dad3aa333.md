# Worker notes: ROOTS-FOUR-THREAD-TEST-RUNS-ON-THE-INSTALLED-WHEEL

- Plan: read AGENTS.md, PLAN.md, python/tests/test_replay.py, test_threads_four.py, tools/gate.sh.
- Fix _compare in test_replay.py to catch both RootsError class trees (no bare Exception).
- Add a test that public errors are caught by pyrmathroots.RootsError (compiled module), normal and _f32.
- Add a gate step running test_threads_four.py against the built wheel in a fresh venv.
- Run tools/gate.sh; it must end with GATE GREEN.
