Resolve the retained MATLAB wrapper style and MEX C lint findings.
Preserve the gateway design and acceptance criteria; change only task files.
Run focused MATLAB checks, then tools/gate.sh and record the result and timings.
MATLAB style now passes at the retained head; reproduced C macro and MEX declaration lint failures, then parenthesized macro arguments and aligned the entry-point parameter names.
Focused checks exposed one further cppcheck variable-scope finding; moved the callback input array into its use block. All MISS_HIT checks and clang-tidy now pass.
Focused MATLAB C lint passes; its build needs the C static library produced earlier by the full gate. Started the complete gate with per-step timing; no gate command changes needed.
Full gate has passed baseline lint, Rust workspace tests, and validation report; waiting for no_std and MATLAB build/test stages.
Gate also passed no_std host tests, docs, microcontroller build, scalar SIMD checks, and aarch64 clippy/build; cross-target tests are running.
Full gate reached MATLAB: generator, MISS_HIT, and C lint pass (0.05s, 0.54s, 1.90s). Octave reports two failing blocks; running verbose tests to identify the remaining runtime defects.
Octave could not resolve package private/call_solver. Added a scoped Octave-only private search path in bisect with automatic restoration; all three Octave blocks now pass. Added path-restoration assertions for success and callback/core errors.
