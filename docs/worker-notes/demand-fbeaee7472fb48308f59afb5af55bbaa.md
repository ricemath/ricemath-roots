Review release workflow prerequisites and existing workflow tests.
Add regression coverage before repairing missing installs, variables, and build steps.
Run focused Rust tests and packaged-crate tests; leave the full gate to the factory.
Found architecture-specific Maven JDK selection; reviewing transitive replay prerequisites before fixes.
Regression test failed on all three Maven Java jobs; added pinned JDK setup and explicit NuGet replay Rust setup.
Found Maven replay requesting catalog_fd2 from production libraries built without catalog; separating replay callbacks from shipped jar.
Focused workflow tests now pass; adding catalog-helper regression and checking the staged Java replay against production jar.
