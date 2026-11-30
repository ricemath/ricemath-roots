Implement the Ridders solver using the shared bracket and evaluation helpers.
Read the plan and interfaces, then add failing replay and error tests before implementation.
Keep solver changes within its module, test, and spec; preserve generated fixtures.
Run focused tests and the project gate, and record evaluation totals for the launcher commit.
Added fixture replay, evaluation-total, error, and numerical edge tests; focused build fails as expected on the missing solver. Implementing a scaled correction with midpoint fallback.
Focused tests pass: all 204 f64 and 193 f32 rows pass routes O/X/P. Totals are 5701 f64 versus bisection 9492, and 4251 f32 versus 6156; checking correction behavior and running the full gate next.
Completed: six Ridders tests pass in standard and no-default-features modes; tools/gate.sh ended GATE GREEN (microcontroller target unavailable, skipped by gate). Commit-message measurements: f64 5701 evaluations vs bisection 9492; f32 4251 vs 6156. No fixture or shared API changes.
