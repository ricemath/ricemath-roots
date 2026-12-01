Implement Python ctypes bindings within the six Python file budget.
Inspect existing implementation, ABI, and gate before editing.
Keep Rust and fixtures unchanged; validate focused tests, lint, and full gate.
Existing bindings use eight Python files; merging errors and solvers into initializer per owner budget. Stub imports currently make signature checks circular.
