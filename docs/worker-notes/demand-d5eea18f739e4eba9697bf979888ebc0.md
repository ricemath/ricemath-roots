Repair the Ada ITP and TOMS748 author changes to meet the 400-line budget.
Read the repository rules and inspect existing solver and replay helpers before editing.
Preserve solver behavior and coverage, then run the focused Ada checks and project gate.
Inspected the 547-line implementation; reducing repeated test setup and declarations while retaining all solver edge cases.
Consolidated exact-zero assertions and invalid-option cases; AUnit is under /usr/share/gpr, so the focused build uses that project path.
Restored the forward declarations required by GNAT style; continuing to reduce the implementation through shared assertions and compact interpolation state.
- 2026-12-04T00:46:03Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: ada/src/ricemath_roots-generic_roots-itp.adb, ada/src/ricemath_roots-generic_roots-toms748.adb, ada/src/ricemath_roots.ads, ada/tests/src/test_itp_toms748.adb, ada/tests/src/test_itp_toms748.ads, ada/tests/src/test_main.adb, docs/worker-notes/demand-d5eea18f739e4eba9697bf979888ebc0.md.
Shared the test callback runner and exact-zero loop; simplified TOMS748 history using duplicate points, which the existing repeated-ordinate guard rejects.
Replaced interpolation setup loops with Ada array comprehensions and consolidated contracts without changing their predicates; checking the new build before the gate.
- 2026-12-04T00:48:34Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: ada/src/ricemath_roots-generic_roots-itp.adb, ada/src/ricemath_roots-generic_roots-toms748.adb, ada/src/ricemath_roots.ads, ada/tests/src/test_itp_toms748.adb, ada/tests/src/test_itp_toms748.ads, ada/tests/src/test_main.adb, docs/worker-notes/demand-d5eea18f739e4eba9697bf979888ebc0.md.
Kept TOMS748 stop handling in its bounded main loop and retained local interpolation helpers; finishing the final line-budget reduction and focused validation.
Reduced the task changes to near the 400-line cap; completing warnings-as-errors compilation and the required gate next.
Final reduction uses the bracket evaluation counter directly; running the full project gate with the installed AUnit project path.
The final added Ada file set is 400 inserted lines (399 net); focused AUnit validation and the full gate are in progress.
Confirmed the strict cap: 400 inserted Ada lines and 399 net Ada lines, excluding required worker notes.
The focused compiler found three test layout issues; shortened the options profile and restored the required end-column layout without increasing the line count.
The gate hit a read-only staticcheck cache; restarted it with XDG and golangci caches in /tmp, leaving repository configuration unchanged.
Final scope check: only the six task Ada paths and the required worker notes differ from the dependency head; inserted Ada lines total exactly 400.
Ada binding found a toolchain mismatch: AUnit is GNAT 14, while auto-selection chose GNAT 16. Selecting installed GNAT 14 in a temporary build configuration for validation.
Go checks now pass with writable caches; the remaining validation issue is selecting the matching GNAT 14 runtime and AUnit combination.
Selected GNAT 14 through a temporary GPR configuration; rebuilding AUnit tests in an isolated temporary build root and repeating the gate with the same configuration.
Validation continues under the matched system compiler; repository scope and the 400 inserted-line total remain unchanged.
GNAT 14 compilation passed; corrected the temporary binder prefix and reran the focused AUnit executable build.
Focused validation passed: all 22 AUnit tests, including ITP/TOMS748 fixture routes and edge cases for both types; waiting for the full gate.
Focused AUnit tests are green and the 400-line budget assertion passes; the gate has progressed through Rust and into MATLAB checks.
No source edits remain. The matched-toolchain full gate is at Go lint checks; focused tests and the exact inserted-line budget have passed.
The full gate passed Ada compilation, formatting, proof, and all 22 AUnit tests; gnatcheck is explicitly skipped because it is not installed. Remaining gate steps cover the Python bindings.
Finished: exactly 400 inserted Ada lines (399 net), all 22 AUnit tests pass, and tools/gate.sh exits 0 with final line GATE GREEN. gnatcheck was unavailable; no git write or publishing action was taken.
