Implement the Ada test catalog and reusable fixture replay for routes P, O, and X.
Read the Rust and Go reference tests and preserve their formulas and tolerances.
Add the four AUnit checks and register them in test_main.adb as authorized.
Run focused Ada tests, exercise the requested mutation, and finish with tools/gate.sh.
- 2026-12-03T05:51:03Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: ada/tests/src/test_main.adb, ada/tests/src/test_replay.adb, ada/tests/src/test_replay.ads, docs/worker-notes/demand-f6013f0421614ebb9fe7be7cef6196ae.md.
Started with the registered catalog test; focused build fails because AUnit is not on the project search path. Catalog formulas are now written; locating the installed AUnit project before compiling.
