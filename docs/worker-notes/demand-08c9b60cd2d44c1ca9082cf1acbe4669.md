Inspect the Ridders equality comparison and the existing project rules.
Reproduce the reported mutation, then add a public regression test if observable.
Document killed or equivalent mutants without changing production code.
Run focused tests, mutation checks when available, and the project gate.
cargo-mutants 27.1.0 is available; the checkout index reports no Rust symbols, so inspect source after the required graph query.
The reported comparison differs only for equal endpoint values; trace initialization and bracket updates to prove whether equality is reachable.
Added f32/f64 public boundary tests and documented the comparison as equivalent: strictly opposite nonzero signs exclude equality.
Initial focused compile rejected redundant numeric casts; replaced them with typed bindings, with no lint exceptions.
All four new tests pass in 0.00 seconds; the complete mutation run continues and the declared project gate has started.
Focused clippy passes with warnings denied; the source diff remains empty. Waiting for complete mutation and gate results.
Mutation and full gate checks remain active; no source changes or new dependency are needed for this equivalent mutant.
The gate passed fixture integrity, formatting, Rust linting, and C linting; no mutation result has required a change to the equivalence proof.
Full workspace test compilation is underway; focused boundary tests and their clippy check already pass.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
First mutation run completed: 54 tested, 45 caught, 8 unviable, 1 equivalent missed, no timeouts. The required repeat has started.
The full gate exited 1 at the existing cppcheck variableScope finding in protected matlab/src/mex_core.c:21; Rust workspace, no_std, and AArch64 tests passed.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
Validation remains active: polling mutation checks and the project gate; production source remains unchanged.
The repeat mutation run finished with the same totals: 54 tested, 45 caught, 8 unviable, 1 equivalent missed, no timeouts. Run the final gate again without changing the protected MATLAB file.
Both mutation runs are complete with identical totals; the final project gate rerun is active.
Both mutation runs are complete with identical totals; the final project gate rerun is active.
Final gate rerun again exited 1 at the unchanged MATLAB cppcheck variableScope finding in matlab/src/mex_core.c:21; it did not print GATE GREEN. All Rust tests, clippy, no_std tests, and AArch64 checks passed.
Finished: four boundary tests pass in 0.00 seconds; both mutation runs report 45 caught, 8 unviable, and the one documented equivalent survivor; no production source or protected paths changed. The unrelated protected MATLAB lint finding remains for the owner.
