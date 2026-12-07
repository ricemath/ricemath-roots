# Worker notes: ROOTS-CORE-2 (revision 5)

Plan: the module, tests, spec and docs page exist from earlier runs. The owner chose option 1:
mark helper specs with `kind: helper` and `export: attach_derivative`, and exempt only those specs
from the solver page, report and fixture checks in tests/validation_pages.rs (and tools/check_specs.py if needed).
Then run the gate until it ends in GATE GREEN.

- Started: read validation_pages.rs, spec/implicit.yaml, check_specs.py.
- Added kind/export lines to spec/implicit.yaml; validation_pages.rs matches exports by export_name and skips helpers in report/fixture checks. 4 implicit + 6 page tests pass. Next: full gate.
