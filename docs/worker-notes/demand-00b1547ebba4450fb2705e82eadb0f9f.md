I will add the Java FFM binding from the local C header and repository bindings.
I will start with a failing Java smoke test, then cover the header, errors, replay and threads.
I will add the Java user page and gate steps and run the project gate offline.
Java 25 is available; sources will compile for Java 22 without dependencies.
- 2026-12-22T17:28:53Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, java/src/test/java/com/ricemath/roots/BindingTest.java.
The initial Java smoke test failed as expected before the binding existed. The FFM binding now compiles; building the local C catalog library for replay.
FFM compilation exposed Java restricted-operation warnings and overload ambiguity. Javadoc now passes; checking native-access compiler configuration before extending replay tests.
The Java smoke solve passes against the C library. The Java user page and language links are written; next I will validate full fixture replay and callback/thread edge cases.
- 2026-12-22T17:31:55Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, go/README.md, java/README.md.
- 2026-12-22T17:32:56Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, go/README.md, java/README.md.
Header coverage finds all 40 C functions. Error details, callback exception identity, recursive calls and four concurrent callers pass. Full two-precision fixture replay is now running.
Corrected the test adapter to store the catalog index with allocateFrom. Added fresh-process loader tests for property precedence, environment, packaged jar, system path and actionable failure.
All 397 fixture rows pass across 2990 Java solves with property, oracle and SciPy reference checks. All loader branches pass. Restarting the gate after its running shell was disrupted by an in-place gate edit.
Added bit-for-bit expansion comparisons for every catalog problem and execution checks for both Java snippets from the user page. The full gate is running on the final gate structure.
Expansion passes all 408 catalog records bit for bit. Both user-page Java examples compile and print exactly their documented output; Javadoc and page checks are clean. Awaiting the full language gate.
Final review confirms complete C coverage and both precision overloads. No fixture, solver, plan, dependency or deployment changes were made; only Java, page navigation, the gate and Java file-set guidance changed.
The full gate has passed native Rust, no_std, SIMD, aarch64 tests under QEMU, C smoke and C header checks. Remaining checks are the existing language bindings and the new Java gate stage.
The full gate continues through the existing language packages; MATLAB lint and native MEX compilation have passed. Java focused checks remain green, and there are no unresolved implementation findings.
The existing Octave package tests are still running without new output. No additional changes are needed; waiting for the complete gate rather than skipping a required check.
MATLAB/Octave completed with 12 passing tests, 2990 fixture solves and 3484 catalog lines. WebAssembly builds, wrapper smoke checks and page examples passed; the gate continues through other languages.
The gate stopped in existing Go staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME under target/tool-cache so no protected directory is written.
The complete gate rerun is using a writable tool cache. All Java functionality, documentation, fixture replay and loader checks are complete; no code change was required for the cache failure.
The writable-cache gate rerun continues; Java implementation and tests remain unchanged while the existing cross-platform checks run.
Gate rerun passed the aarch64 native tests and continues through C and MATLAB with the writable cache in place.
Still waiting for the existing Octave package replay in the complete gate. The run has reported no new failure.
Octave catalog replay completed successfully. Waiting for the remainder of the full gate with all Java acceptance tests already passing independently.
- 2026-12-22T17:44:36Z launcher: no commit for 60 s; 1063 s elapsed. Files changed so far: AGENTS.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, go/README.md.
Writable-cache rerun cleared Go staticcheck and golangci-lint with zero issues, then passed Go race tests. Continuing the complete gate without skipping any stage.
Disabled optional JVM performance data in test child processes to avoid an observed shared-/tmp lock warning contaminating example output. Documentation and loader tests pass again.
Documentation and loader subprocess checks pass after removing optional JVM performance-file contention; full gate is in cross-language validation.
The gate passed Go lint, race tests and cross builds, then failed because git archive did not produce a valid tar stream in the existing standalone-module check. Investigating the checkout tool behavior before deciding the smallest permitted fix.
Confirmed the launcher Git shim truncates archive stdout to 12288 bytes while /usr/bin/git returns 276480 bytes. Rerunning unchanged gate with a temporary PATH entry selecting system Git for its read-only grep/archive checks, plus the writable cache.
- 2026-12-22T17:47:39Z launcher: no commit for 60 s; 1246 s elapsed. Files changed so far: AGENTS.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, go/README.md.
Final gate rerun has both environment fixes in place: system Git produces complete read-only archives, and language tool caches use target/tool-cache. Waiting for the unchanged required gate to finish.
The final gate rerun is in Octave after passing native and cross-platform checks again. No implementation changes are pending.
- 2026-12-22T17:50:41Z launcher: no commit for 60 s; 1428 s elapsed. Files changed so far: AGENTS.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, go/README.md.
The final run cleared Octave and WebAssembly again and is passing through Go with valid system-Git archives. Java sources and all focused checks are final.
System Git fixed the standalone Go/Ada archive checks. Ada proof and C-binding agreement passed, but the existing Ada AUnit test_newton_bracket.adb has style compilation errors that the current gate continues past; left Ada untouched as outside Java scope. Fortran and COBOL passed; Python is running.
- 2026-12-22T17:52:12Z launcher: no commit for 60 s; 1519 s elapsed. Files changed so far: AGENTS.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-00b1547ebba4450fb2705e82eadb0f9f.md, go/README.md.
Python binding tests passed (105), and wheel install/replay tests passed (10 and 5). Full gate continues through packaging checks before Perl, Excel, R and Java.
