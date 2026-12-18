Refactory 18: cobol/src/trampoline.c had 23 gcc v1 warnings (strict-prototypes, missing-prototypes, pedantic).
Fix: add prototypes, typed function-pointer casts at the call sites, and memcpy for fn-pointer to void* (no arithmetic touched).
Result: gcc with the gate flags and -fanalyzer prints nothing. The file has no baseline.txt entry, so no baseline change.
