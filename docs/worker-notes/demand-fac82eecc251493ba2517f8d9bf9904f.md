I will add public-API regression tests for the listed solver mutants and document equivalent cases.
I will inspect the plan, provenance, solver code, and existing tests before choosing exact boundary cases.
Production source and generated fixtures will remain unchanged; temporary mutations will be restored.
I will run focused tests, available mutation checks, and the declared gate, and record remaining limits.
Added boundary tests for signed zero, endpoint ties, adjacent floats, expansion overflow, and exact interpolation steps; the initial mutation run is active with two workers to obey the repository CPU limit.
The first seven public API tests pass; added exact ITP truncation and finite-extreme width cases. Initial checks also confirmed max_iter=0 is invalid, so the endpoint-tie test uses a valid one-step budget.
Added exact linear interpolation, binary-unit invariance, derivative-unit invariance, and nonfinite-derivative checks; reviewing mutation outcomes while the initial sweep runs.
Corrected a Rust generic-closure type mismatch in the unit-invariance helper; isolated a reported survivor for direct rechecking with the now-stable test file.
All 15 focused tests pass in under a second. Started the final full mutation sweep and the project gate; added translated interpolation and exact half-width safeguard cases after reviewing initial survivors.
Formatting and clippy passed. Removed the redundant untranslated linear test to keep room within the 400-line change limit; the stronger translated test checks the same exact-root contract.
The initial snapshot has survivors and many build-unviable mutations; the final sweep uses the expanded tests. Checking one build-unviable comparison separately before claiming any mutation coverage count.
Added a Ridders test where rounding places the correction exactly on each retained endpoint; it checks that neither endpoint is reevaluated. All workspace tests in the gate have passed so far.
Drafted six equivalence proofs and all eight timeout analyses. Mutation counts remain explicitly pending until the final sweep finishes; no survivor is being called equivalent merely because it survives.
Refined the Newton timeout proof: multiplying the zero counter disables both the limit and interior-step safeguard, permitting a finite two-point cycle. Production code remains unchanged.
The gate completed with GATE GREEN, including C and WebAssembly checks. The expanded mutation sweep is still running; its outcomes will determine the final killed and unresolved counts.
The final sweep exposed the other midpoint-rounding direction: expanded the adjacent-float test to cover both even and odd lower significands, so rounding to either endpoint is checked.
Added an independent inverse-quadratic check using sqrt(x)-2 at exact-square abscissae; its known inverse polynomial predicts x=4 without reproducing solver arithmetic.
All 16 focused tests pass. Simplified a shared test helper to reserve space for the final survivor table within the repository line budget.
Started a targeted recheck of the exact 70 supplied mutants against the current regression test binary; this isolates their coverage from unrelated generated mutations and incorporates the latest boundary tests.
Replaced derivative unit invariance with exact quadratic and cubic Newton traces, directly checking whether the two-step half-width safeguard accepts or bisects each step.
- 2026-11-30T06:38:42Z launcher: no commit for 60 s; 817 s elapsed. Files changed so far: docs/mutants/other-solvers.md, docs/worker-notes/demand-fac82eecc251493ba2517f8d9bf9904f.md, tests/mutants_other_solvers.rs.
The targeted sweep identifies remaining ITP budget cases. Added projection and zero-tolerance equivalence tests, an asymmetric overflowing-width test, and a decreasing-function Ridders direction check; replaced the broad unit helper to retain the line budget.
Added extreme ordinate ratios that normalize an interpolated root to exactly either endpoint; the public evaluation trace must show midpoint fallback, covering the candidate guards and boolean mutations.
Strict admissibility-bound tests pass. Extended the ITP epsilon check to near-minimum-normal coordinates, where subnormal rounding can distinguish the remaining multiplier mutation.
All 20 focused tests passed, including the subnormal-coordinate epsilon check. Removed the redundant upper-start test: the exact half-width trace already starts at the upper endpoint and detects its rejection.
The supplied-mutant recheck caught the subnormal epsilon mutation. One overflow-width division mutant survived a coincidental projection equality; tightened that test's tolerance to separate the projected points.
The 70-mutant sweep finished with 63 caught and seven survivors: six proven equivalents plus the overflow division case now under isolated recheck. The final complete sweep is running against the strengthened tests.
The isolated overflow division mutant is caught. Combined targeted evidence now accounts for all 70 supplied mutants: 64 caught and six proven equivalents; the final full sweep and gate are still running.
The final gate passed with GATE GREEN on the current tests, including no_std, C, and WebAssembly checks. Waiting for the full mutation sweep to complete before the final report.
- 2026-11-30T06:46:16Z launcher: no commit for 60 s; 1271 s elapsed. Files changed so far: docs/mutants/other-solvers.md, docs/worker-notes/demand-fac82eecc251493ba2517f8d9bf9904f.md, tests/mutants_other_solvers.rs.
The earlier full sweep finished; the current full sweep now advances without competing work. Its remaining survivors will be cross-checked against the targeted results and equivalence table.
The current full sweep passed the Chandrupatla guard and interpolation mutations; only its three proven ordering/admissibility equivalents survive so far.
The full sweep reached the ITP setup timeouts, matching the documented unbounded-loop mechanisms; the overflow division survivor is explicitly recorded with its successful isolated recheck.
- 2026-11-30T06:50:17Z launcher: no commit for 60 s; 1512 s elapsed. Files changed so far: docs/mutants/other-solvers.md, docs/worker-notes/demand-fac82eecc251493ba2517f8d9bf9904f.md, tests/mutants_other_solvers.rs.
The full sweep has passed the ITP arithmetic tests apart from the already rechecked overflow division snapshot; proceeding through Newton and Ridders with the expected timeout audit intact.
Kept both overflow projection tolerances in the test, preserving all earlier checks while adding the division-mutant check. Focused tests pass; the full sweep is finishing its last module.
The full sweep finished: 320 caught, 55 build-unviable, eight timeouts, and seven survivors. Iteration now rechecks only the seven survivors and eight timeouts with both overflow tolerances retained.
- 2026-11-30T06:53:48Z launcher: no commit for 60 s; 1724 s elapsed. Files changed so far: docs/mutants/other-solvers.md, docs/worker-notes/demand-fac82eecc251493ba2517f8d9bf9904f.md, tests/mutants_other_solvers.rs.
Iteration caught the remaining overflow division mutant; only documented equivalents and the expected setup/counter timeouts remain. Preparing the final audit totals and post-mutation gate run.
Complete: 64 supplied mutants caught, six equivalent survivors documented, all eight timeout mechanisms audited; 19 focused tests pass, protected sources unchanged, and the post-mutation gate ends with GATE GREEN.
