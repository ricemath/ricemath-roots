Review the existing Python ctypes package and the two author post-check findings.
Reduce the reported function count without changing the public API or task plan.
Run refurb, strict Ruff, focused package tests, and the declared project gate.
Keep changes within the Python package, tests, gate, and this required work record.
Baseline: both focused tests and strict Ruff pass; refurb also exits cleanly locally. The initializer has nine function definitions; move ABI-default loading into the native module to meet the per-file budget of eight.
Moved precision-default loading to _native.defaults; initializer now has eight functions. Added explicit-versus-implicit defaults coverage for both precisions. Ruff, formatting, refurb targeting Python 3.10, and both package tests pass (0.13 seconds); start the full gate next.
The gate passed Rust, C and WebAssembly checks, then stopped because Go tried to write its cache outside the writable sandbox. Retry with GOCACHE and XDG_CACHE_HOME under /tmp; no repository configuration changes needed.
The sandbox-cache retry passed Rust/C/WebAssembly checks and Go build/vet; Go lint checks are now running. The existing error/solver module split remains deferred to a later row because of the six-file budget; retain that explanation in the launcher commit message.
Go lint reports zero issues; race tests and benchmark step passed. The gate is compiling its existing cross-platform Go targets with the sandbox-local cache before running the final Python checks.
Complete: full tools/gate.sh exited 0 and ended GATE GREEN with sandbox-local Go/XDG caches. Both Python gate steps ran; tests passed in 0.24 seconds. Strict Ruff, formatting, refurb, and the eight-function maximum check passed. Cargo.lock and gate configuration were not changed; no git writes were run.
