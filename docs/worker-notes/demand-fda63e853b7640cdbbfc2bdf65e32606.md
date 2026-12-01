Port ITP and TOMS748 from the repository Rust implementations into four Go files.
Write replay, error, endpoint and interpolation tests before solver code.
Preserve floating-point rounding and existing API; keep each TOMS748 helper small.
Run focused race tests, Go lint and the full project gate; launcher handles commits.
Source and test behavior reviewed; empty CodeGraph index required direct reads. Writing failing Go tests next.
Tests written first; initial run hit read-only Go cache. Retry uses /tmp cache. Both solver ports now written.
Focused race tests pass: ITP totals 5469/4128, TOMS748 totals 6016/4311; all replay bounds and helper cases pass. Lint running.
Lint exposed function statement limits and close-ordinate test complexity; split helpers and guarded interpolation indexes.
Focused race tests pass after helper splits. Resolving final lint formatting and statement checks; starting full gate.
Four Go files now meet 400-line cap; full gate has passed Rust tests, no_std and documentation checks.
First gate passed Rust/C/WebAssembly, then caught invalid error fields introduced during line cleanup. Fixed error literals; rerunning Go lint and focused tests.
Restored exact Rust error locations and singularity case, plus bit checks; four Go files total 400 lines. Running final gate.
Final line count confirmed: 400 Go lines. Lint reports zero issues; final gate in progress.
Second gate reached Go staticcheck; read-only default cache blocked it. Set XDG_CACHE_HOME under /tmp and rerun unchanged gate.
Complete: tools/gate.sh exits 0 with final line GATE GREEN; Go race tests, formatting, staticcheck, lint and five cross builds pass. Four new Go files total 400 lines; only required worker notes added outside them. No git writes or publishing performed.
