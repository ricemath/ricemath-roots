# Worker notes: ROOTS-SVERIF-FIX-R2-3-DOCS-AND-TOOL-CHECKS

Plan: read docs/sverif/report.md finding F4, then check D1.13, D1.16, D6.1-D6.9, D7.4, D7.5, D7.9
against the repo (docs, tests/common/replay.rs, spec validation files, cargo mutants availability).
Record each as yes / no / SKIPPED (named missing tool or source) with evidence in the report.
Each "no" names a finding with a grade. Then run tools/gate.sh until GATE GREEN.

- Started: reading report.md.
