Implement Ada ITP and TOMS748 within the named solver and test files.
Read the plan and existing solver API, then add failing AUnit tests before bodies.
Port the numerical behavior from the repository Rust and Go implementations.
Run focused Ada tests and the declared project gate; leave git writes to the launcher.
Located indexed generic/suite units in ricemath_roots.ads and test_main.adb; use the authorized narrow container edits. Added AUnit replay and edge-case tests first and attempted their build.
AUnit is not on the configured project path; focused test build stops at missing aunit.gpr. Added ITP and the two API contracts; implementing the TOMS748 phase machine next.
Both solver bodies are written. First library build identified Ada style ordering and formatting issues; corrected helper ordering and formatted the new files. AUnit and gnatcheck are absent from installed tool paths.
Library build and GNATformat check pass. Found system AUnit project under /usr/share/gpr; retrying focused tests with that explicit search path while the full gate runs.
Focused build now uses system AUnit; its compiler warned on anonymous suite allocations, including the pre-existing adjacent registration. Qualified both allocation types without suppressing warnings. Full gate has passed initial checks and Rust workspace tests.
Focused compilation found a misspelled floating-point exponent attribute in the new scale test; corrected it to Machine_Emax. Rebuilt and launched the full AUnit suite; gate continues through language bindings.
New AUnit sources compile after fixing helper order. Linking exposed mixed GNAT toolchains (system AUnit 14 versus Alire binder 16); retrying with a consistent system PATH and separate build root, without changing project configuration.
The system lacks gprbuild itself, so invoke the installed gprbuild by absolute path with system compiler/binder first. New tests cover replays, errors/counts, exact zeros, tolerance equality, adjacent floats, extreme ordinate scaling and interpolation fallbacks.
First full gate stopped at staticcheck trying to write its read-only home cache. Restarted the unchanged gate with writable build-cache environment variables and a consistent system Ada toolchain. Change totals remain within the 550-line allowance.
PATH alone did not override gprbuild's auto-selected Alire binder. Generated a temporary system-GNAT build configuration and retried the AUnit executable with explicit compiler selection. Library formatting remains green.
System toolchain discovery needs its GNU target triplet; retrying explicit x86_64-linux-gnu. Gate rerun is progressing with caches inside target/. No source or fixture scope was broadened.
Root cause: system gcc defaults to 15 while system GNAT/AUnit are 14, so discovery falls back to Alire 16. Selected versioned GNAT14 tools through temporary executable links to obtain a coherent test build.
Compiler discovery recognizes only Alire as an Ada toolchain, despite installed GNAT14 utilities. Obtaining its generated configuration to explicitly align compiler, runtime and binder with system AUnit; remaining obstacle is environmental, not a test-source compilation error.
Built an explicit temporary GNAT14 configuration from gprbuild's generated configuration, selecting gcc-14, the matching runtime, and the system binder. Gate passed Go lint and race tests with writable caches.
Explicit GNAT14 source compilation succeeded. Corrected gprbind's target-prefix executable naming for the final link. Diff whitespace check passes; 548 added Ada lines, four new Ada files, plus required notes.
AUnit suite passed: all 22 tests, zero failures/errors, 0.20 seconds. Both ITP and TOMS748 passed all 204 Long_Float and 193 Float fixture rows with P/O/X checks and evaluation bounds, plus new edge cases.
Verified GPR_CONFIG selects the working GNAT14 configuration for binding. Started final unchanged gate with that environment and writable caches. The gate explicitly skips absent gnatcheck; SPARK proof passed on the prior run.
Forced the gate's own Ada build directory to rebuild with GNAT14 so stale GNAT16 objects cannot mask the environment correction. Dedicated GNAT14 AUnit suite already passes all 22 tests.
Final gate is running; all numerical source changes are complete and dedicated AUnit coverage is green. Waiting for rebuild and remaining gate stages, with no further source edits planned.
The gate build directory now also runs all 22 AUnit tests successfully with GNAT14. Waiting for the final full gate to reach Ada and the remaining binding checks; no source changes since the passing suite.
Earlier gate run reached GATE GREEN after all binding checks, but had used the mismatched Ada linker; retaining the final configured run to verify the Ada step itself is clean. Independent gate-directory AUnit run is green.
Final configured gate passed the Ada build, formatting and all 22 AUnit tests. gnatcheck is unavailable and skipped; gnatprove reports all checks proved while noting partial data-representation generation under the system toolchain. Remaining Python tests passed; Perl checks are finishing.
COMPLETE: final configured tools/gate.sh exited 0 with last line GATE GREEN; Ada numerical tests all pass. Final scope/whitespace checks passed; no git writes, publishing or remote actions performed.
