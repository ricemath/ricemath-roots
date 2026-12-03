Implement the Ada test catalog and reusable fixture replay for routes P, O, and X.
Read the Rust and Go reference tests and preserve their formulas and tolerances.
Add the four AUnit checks and register them in test_main.adb as authorized.
Run focused Ada tests, exercise the requested mutation, and finish with tools/gate.sh.
- 2026-12-03T05:51:03Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: ada/tests/src/test_main.adb, ada/tests/src/test_replay.adb, ada/tests/src/test_replay.ads, docs/worker-notes/demand-f6013f0421614ebb9fe7be7cef6196ae.md.
Started with the registered catalog test; focused build fails because AUnit is not on the project search path. Catalog formulas are now written; locating the installed AUnit project before compiling.
Implemented catalog and reusable replay, preserving route O/X constants and bitwise value checks. AUnit is installed in the Alire cache; next compile using its project path and complete all four tests.
Focused build exposed alphabetical-body style requirements and an indexed-unit generic body lookup error. Fixing style and checking whether the lookup is caused by the new generic replay instantiation.
Catalog and generic helper now compile under strict style. Instantiating replay still hits GNAT's indexed generic body lookup; testing a local instantiation workaround within scoped test code.
Local Generic_Roots instances resolve the indexed-body lookup without library edits. Focused AUnit run passes both fixture replays: 204/193 rows, zero skipped, 9492/6156 evaluations. Next split the four named tests and exercise adversarial outcomes.
Reused the existing Fixtures reader to avoid duplicate parsing. Added separate named AUnit registrations and adversarial route P checks for out-of-bracket roots and incorrect function values; tightening the implementation to the row line budget.
All fixture formulas pass; the new negative P checks are in place. Consolidating short blocks to meet the 400-line cap while preserving GNAT style and all route checks.
The full new suite compiles with warnings as errors. Four named tests now cover both replays and catalog properties, including malicious root/value results; next run the Lo mutation and the complete project gate.
Requested mutation proved: returning Lo instead of the estimate fails both replay tests with row-specific route P value mismatches (exit 1). Mutation restored; include this result in the launcher commit message.
The Lo mutation failed as required and was restored. The full gate is running; final review is checking line limits and retaining the exact O/X tolerances and all four named tests.
- 2026-12-03T06:08:08Z launcher: no commit for 60 s; 1145 s elapsed. Files changed so far: ada/tests/src/catalog.adb, ada/tests/src/catalog.ads, ada/tests/src/generic_replay.adb, ada/tests/src/generic_replay.ads, ada/tests/src/test_main.adb, ada/tests/src/test_replay.adb, ada/tests/src/test_replay.ads, docs/worker-notes/demand-f6013f0421614ebb9fe7be7cef6196ae.md.
- 2026-12-03T06:09:39Z launcher: no commit for 60 s; 1236 s elapsed. Files changed so far: ada/tests/src/catalog.adb, ada/tests/src/catalog.ads, ada/tests/src/generic_replay.adb, ada/tests/src/generic_replay.ads, ada/tests/src/test_main.adb, ada/tests/src/test_replay.adb, ada/tests/src/test_replay.ads, docs/worker-notes/demand-f6013f0421614ebb9fe7be7cef6196ae.md.
