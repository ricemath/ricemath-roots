I will reproduce the Ada gate failures and inspect the formatter and proof configuration.
I will keep changes within the Ada task scope and preserve the gate checks.
I will run focused Ada checks followed by the declared project gate and record the outcome.
The formatting check passes; focused GNATprove reproduces invalid representation JSON for the multi-unit source. I will separate its units into conventional files and rerun Ada checks.
Separated five library units into conventional source files and removed indexed naming overrides. The library builds and GNATprove proves all checks; AUnit test build is blocked by the missing aunit project. Next: full gate.
