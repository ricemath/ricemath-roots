Review release workflow prerequisites and existing regression tests.
Fix the reported Java replay generator lint errors without lint exceptions.
Run focused workflow, lint, and packaged-crate tests; the factory runs the full gate.
The merged head already contains release prerequisite fixes and regression tests. Split two long generated Java lines to remove Ruff E501 and the resulting baseline mismatch.
