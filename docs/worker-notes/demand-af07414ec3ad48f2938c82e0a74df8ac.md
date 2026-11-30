Implement catalog replay through exported C functions and concurrent deterministic calls.
Read repository rules and shared API before writing tests; retain the authorized file scope.
Add libm as a normal capi dependency for the shared catalog, then verify replay and threads.
Measure a deliberate result-field mutation and run the declared gate; leave commit handling to the launcher.
Initial replay test failed to compile because capi did not name libm; added the authorized normal dependency so shared catalog functions resolve. Replay covers errors as well as successes for all 204 problems per type; thread test compares every exported result field.
