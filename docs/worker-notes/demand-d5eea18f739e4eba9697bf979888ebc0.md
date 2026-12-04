Repair the Ada ITP and TOMS748 author changes to meet the 400-line budget.
Read the repository rules and inspect existing solver and replay helpers before editing.
Preserve solver behavior and coverage, then run the focused Ada checks and project gate.
Inspected the 547-line implementation; reducing repeated test setup and declarations while retaining all solver edge cases.
Consolidated exact-zero assertions and invalid-option cases; AUnit is under /usr/share/gpr, so the focused build uses that project path.
Restored the forward declarations required by GNAT style; continuing to reduce the implementation through shared assertions and compact interpolation state.
