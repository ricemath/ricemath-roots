Implement catalog replay through exported C functions and concurrent deterministic calls.
Read repository rules and shared API before writing tests; retain the authorized file scope.
Add libm as a normal capi dependency for the shared catalog, then verify replay and threads.
Measure a deliberate result-field mutation and run the declared gate; leave commit handling to the launcher.
Initial replay test failed to compile because capi did not name libm; added the authorized normal dependency so shared catalog functions resolve. Replay covers errors as well as successes for all 204 problems per type; thread test compares every exported result field.
Focused tests and clippy passed. Each type replays 1,742 calls: six bracketing solvers and expansion 204 each, Newton and Halley 157 each; four threads passed 20 catalog repetitions each in 0.196143 s.
Mutation check: temporarily changed successful C result iterations to 0; replay exited 101, listing problem/solver/type differences such as original.01.00 bisect f32. A follow-up assertion used the family name instead of the catalog id and failed; the finally block restored capi/src/lib.rs byte for byte, and both focused tests passed afterward. No library fix was needed.
The only dependency change is normal libm in capi, needed because its integration tests compile the shared catalog's libm calls; Cargo.lock gained only libm in the capi dependency list. Next measure workspace test overhead and run the declared gate.
Warm workspace test-phase timing: without the new tests 2.968073 s; with them 0.436868 s; measured gate test-phase addition -2.531206 s (wall-clock timing includes scheduling noise).
