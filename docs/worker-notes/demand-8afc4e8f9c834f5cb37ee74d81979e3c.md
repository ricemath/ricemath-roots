Inspect the inherited gate and workflow changes against the retained prerequisite failures.
Keep all implementation edits within tools/gate.sh and existing workflow files.
Exercise missing-prerequisite regression tests, then run the declared gate.
Record actual blockers without weakening required checks or changing machine services.
Checked inherited workflow: gate job already invokes tools/gate.sh; missing-target regression tests pass. Checking the current environment for retained tool failures.
Gate failed at missing gnatformat; no installed executable found. Added aggregate prerequisite diagnostics and Node regression cases without bypassing checks.
Verified: bash -n and git diff --check pass; gate prerequisite Node regressions pass in 0.619 seconds. Full gate exits 1 and now reports both absent Ada tools: gnatformat and gnatcheck.
Finished implementation and regression coverage. Workflow already runs tools/gate.sh and was unchanged. Full gate needs a rerun on a machine with gnatformat and gnatcheck; required checks remain enforced.
