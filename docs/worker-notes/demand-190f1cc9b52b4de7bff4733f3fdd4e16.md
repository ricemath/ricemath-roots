Implement the planned Newton and Halley solvers within their module, tests, and specs.
Read the plan and shared API first, then add failing derivative replay and error tests.
Use bracket safeguards and shared evaluation helpers; preserve generated fixtures.
Run focused tests and the project gate, and record row counts and evaluation totals here for the launcher commit.
Added failing tests (missing solver imports confirmed), then implemented shared safeguarded iteration and both exact public signatures; now running derivative-only replay and error cases.
All initial replay routes passed: Newton f64 5515/f32 3542, Halley f64 2616/f32 2711; 157/147 rows. Same-row bisection 7312/4922, full-fixture baseline 9492/6156. Added direct two-step stagnation and Halley invalid-correction checks before the gate.
Final: 11 focused tests pass in 0.01 s; tools/gate.sh ended GATE GREEN, including clippy, docs, all tests and no_std host tests; microcontroller target unavailable (gate skipped it). Specs implemented; fixtures and shared helpers untouched. Launcher commit measurements: Newton f64=5515 f32=3542; Halley f64=2616 f32=2711; replay rows f64=157 f32=147; bisection same rows=7312/4922 and full rows=9492/6156. No git writes performed.
