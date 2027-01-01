Review release workflow prerequisites and existing regression tests.
Fix the reported Java replay generator lint errors without lint exceptions.
Run focused workflow, lint, and packaged-crate tests; the factory runs the full gate.
The merged head already contains release prerequisite fixes and regression tests. Split two long generated Java lines to remove Ruff E501 and the resulting baseline mismatch.
Ruff and lint-baseline checks pass. All 19 focused workflow tests and cargo fmt pass; next check the packaged crate and compile the staged Java replay.
Packaged-crate checks pass: 14 tests across CPAN prerequisites, CI workflow, and release fetch checks. The Java 22 warning-as-error compile and embedded-library replay are running.
Completed: fixed both E501 findings without exceptions; all requested lint checks pass, 19 repository workflow tests and 14 packaged-crate tests pass, and Java replay passes 397 fixture rows / 2990 solves plus 408 expansion results. Full gate intentionally left to the factory under the session rule.
