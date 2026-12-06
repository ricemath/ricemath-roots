I will inspect the repository rules and the Ada formatting gate.
I will correct the reported ricemath_roots.ads formatting within the task scope.
I will run the focused formatting check and the declared full gate to verify the fix.
Reproduced the five formatter failures; gnatformat changed only line wrapping in Expand_Bracket's postcondition, and its project-wide check now passes. Next: run the full gate.
The gate has passed fixture/spec checks, lint, Rust workspace tests, no_std tests, documentation, and the microcontroller build; SIMD and remaining language checks are running.
