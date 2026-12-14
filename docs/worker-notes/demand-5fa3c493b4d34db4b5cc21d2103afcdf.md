I will inspect the repository plan and Excel build rules, then reproduce the reported gate failure.
I will keep changes within the Excel task scope and preserve the authorized branch.
I will add or update focused regression coverage before fixing the confirmed failure.
I will run the focused checks and tools/gate.sh, recording outcomes and any environment limits.
Metadata and manifest checks pass; standalone dispatch tests lack the gate-provided wasm path. Full gate is running; checking Excel lint and emitted build next.
Excel lint and formatting pass. Added a runtime regression for the startup error factory: it currently uses a nonexistent global ErrorCode instead of CustomFunctions.ErrorCode; reproducing against real wasm before fixing it.
