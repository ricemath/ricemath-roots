# Worker notes: ROOTS-FOUR-THREAD-TEST-RUNS-ON-THE-INSTALLED-WHEEL

- Plan: read AGENTS.md, PLAN.md, python/tests/test_replay.py, test_threads_four.py, tools/gate.sh.
- Fix _compare in test_replay.py to catch both RootsError class trees (no bare Exception).
- Add a test that public errors are caught by pyrmathroots.RootsError (compiled module), normal and _f32.
- Add a gate step running test_threads_four.py against the built wheel in a fresh venv.
- Run tools/gate.sh; it must end with GATE GREEN.
- 2026-12-25T05:50:29Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:51:29Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:52:30Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:53:31Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:54:31Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:55:32Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:56:34Z launcher: no commit for 61 s; 486 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:57:35Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:58:36Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T05:59:37Z launcher: no commit for 61 s; 669 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T06:00:38Z launcher: no commit for 60 s; 731 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T06:01:40Z launcher: no commit for 60 s; 792 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-25T06:03:43Z launcher: no commit for 61 s; 915 s elapsed. Files changed so far: docs/worker-notes/demand-f8ae1f1b4a0b425db666bb6dad3aa333.md, python/tests/test_error_classes.py, python/tests/test_replay.py, tools/gate.sh.
