I will inspect the existing gate and workflow within the authorized task scope.
I will preserve strict missing-prerequisite failures and investigate the retained tool failures.
I will run the prerequisite regression checks and the declared gate, then record evidence.
Inspection: strict prerequisite checks and Node regression tests already exist; investigating actual installed tool paths before changing behavior.
Focused self-test passed. Full gate exits 1 because gnatformat and gnatcheck are unavailable; checking supported installation prefixes without weakening checks.
Changed only the CI gate job: pinned its three actions and added the AArch64 target required by the shared gate.
Validation: bash syntax and Node prerequisite regressions pass; workflow assertions confirm the shared command, full action hashes, and all three targets.
Final: CI corrections and focused checks are complete. The full gate was run and exits 1 at prerequisite validation: gnatformat and gnatcheck are not installed. No tools were bypassed, no external installations or protected paths were changed, and GATE GREEN cannot be claimed on this machine.
