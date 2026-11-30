Implement the Ridders solver using the shared bracket and evaluation helpers.
Read the plan and interfaces, then add failing replay and error tests before implementation.
Keep solver changes within its module, test, and spec; preserve generated fixtures.
Run focused tests and the project gate, and record evaluation totals for the launcher commit.
Added fixture replay, evaluation-total, error, and numerical edge tests; focused build fails as expected on the missing solver. Implementing a scaled correction with midpoint fallback.
