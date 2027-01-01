Review release workflow prerequisites and existing workflow tests.
Add regression coverage before repairing missing installs, variables, and build steps.
Run focused Rust tests and packaged-crate tests; leave the full gate to the factory.
Found architecture-specific Maven JDK selection; reviewing transitive replay prerequisites before fixes.
Regression test failed on all three Maven Java jobs; added pinned JDK setup and explicit NuGet replay Rust setup.
Found Maven replay requesting catalog_fd2 from production libraries built without catalog; separating replay callbacks from shipped jar.
Focused workflow tests now pass; adding catalog-helper regression and checking the staged Java replay against production jar.
Java replay passed: 397 fixture rows, 2990 solves, and 408 expansion results. Corrected inherited bibliography link; fixing the final assertion lint before repeating focused and package checks.
Final focused suite passed: 30 Rust tests, clippy without warnings, parts, exact numbers, npm workflow and repository basics checks. Packaged tests repeated after final regression changes; full gate reserved for factory.
Final: 30 focused Rust tests and 15 unpacked-crate tests pass; production-jar Java replay passes. Clippy, Ruff, formatting, parts, exact numbers, npm workflow and basics checks pass. Full gate remains for factory as required; no publish or git write performed.
