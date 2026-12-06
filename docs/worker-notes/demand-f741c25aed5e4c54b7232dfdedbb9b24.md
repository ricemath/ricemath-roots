I will reproduce the Ada gate failures and inspect the formatter and proof configuration.
I will keep changes within the Ada task scope and preserve the gate checks.
I will run focused Ada checks followed by the declared project gate and record the outcome.
The formatting check passes; focused GNATprove reproduces invalid representation JSON for the multi-unit source. I will separate its units into conventional files and rerun Ada checks.
Separated five library units into conventional source files and removed indexed naming overrides. The library builds and GNATprove proves all checks; AUnit test build is blocked by the missing aunit project. Next: full gate.
The full gate has passed Rust tests, fixture integrity, and initial lint/build checks so far. No solver arithmetic changed; the fix only separates Ada compilation units and their project naming.
Rust host and AArch64 SIMD tests, C smoke checks, and MATLAB lint checks have passed. The gate is still running the remaining language checks; the Ada proof failure is resolved by the source-file split.
The full gate stopped at Go staticcheck because its default cache is read-only in this sandbox. I will rerun with XDG_CACHE_HOME directed to target/cache, without changing gate checks.
The rerun passed Go staticcheck and golangci-lint with the writable cache; Go race tests also passed. Waiting for the Ada and remaining checks to complete.
Completed: the full gate ended GATE GREEN with XDG_CACHE_HOME set to target/cache. Ada build, formatting, and GNATprove passed; AUnit and gnatcheck were skipped because they are not installed. No solver behavior, fixtures, or gate checks changed.
