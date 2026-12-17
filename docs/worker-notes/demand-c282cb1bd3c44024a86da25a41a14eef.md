Plan: add cobol/ (copybooks, C trampoline shim, tests over the C library, README, run_tests.sh), a gate step, and a COBOL entry in tools/check_pages.py.
Reason: owner request; cobc is installed. A COBOL entry takes pointers only (no by-value double, int result), so a C callback needs a small C trampoline.
Wrote copybooks, trampoline, api and replay tests, README, gate step, check_pages entry. cobc could not be run in this session (command needs approval), so the tests are not compiled yet.
