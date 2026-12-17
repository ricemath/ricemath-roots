Plan: add cobol/ (copybooks, C trampoline shim, tests over the C library, README, run_tests.sh), a gate step, and a COBOL entry in tools/check_pages.py.
Reason: owner request; cobc is installed. A COBOL entry takes pointers only (no by-value double, int result), so a C callback needs a small C trampoline.
