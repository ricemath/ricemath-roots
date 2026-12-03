Inspect the inherited gate and workflow changes against the retained prerequisite failures.
Keep all implementation edits within tools/gate.sh and existing workflow files.
Exercise missing-prerequisite regression tests, then run the declared gate.
Record actual blockers without weakening required checks or changing machine services.
Checked inherited workflow: gate job already invokes tools/gate.sh; missing-target regression tests pass. Checking the current environment for retained tool failures.
Gate failed at missing gnatformat; no installed executable found. Added aggregate prerequisite diagnostics and Node regression cases without bypassing checks.
