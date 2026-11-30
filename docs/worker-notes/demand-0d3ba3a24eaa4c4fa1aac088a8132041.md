I will complete the WebAssembly user document and add its executable Node example.
I will restrict product changes to the six paths named in the work packet.
I will verify the example output against the document, exercise a deliberate mismatch, and run the project gate.
The launcher owns commits; validation results and timings will be recorded here for its commit message.
The initial example invocation failed as expected because the example did not exist; Node and the wasm target are installed. Added the gate check and the four-call example; building the default module to capture its output.
The first isolated timing command omitted the gate's step helper and exited before running the check; the complete gate mutation run includes the helper and is running now. Expected output was copied directly from the successful Node invocation.
Deliberate expected-output number mutation: full gate exit 1 after 15.644 seconds; correct document restored in finally. See terminal output for the failure location.
Commit-message validation: changing one expected root digit made the full gate fail at the new WebAssembly example diff (exit 1); restored generated output. The added gate step passed in 0.057 seconds, including prerequisites and comparison.
Restored full gate: exit 0 in 2.328 seconds.
Finished: full gate exited 0 with final gate line GATE GREEN; no WebAssembly checks skipped (only the existing unavailable microcontroller target skipped). Verified all prior gate steps unchanged and changes confined to the six requested paths plus this required note. Launcher commit message should include the deliberate mismatch failure and 0.057 seconds added by the example step. No git writes performed.
