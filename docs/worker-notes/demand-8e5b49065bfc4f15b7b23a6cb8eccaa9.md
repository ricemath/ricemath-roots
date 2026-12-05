I will reproduce the reported TypeScript finding in wasm/js/roots.js.
I will make the smallest type-only correction that preserves runtime behavior and public signatures.
I will compare the lint baseline and run focused checks plus tools/gate.sh.
I will keep all implementation changes within the assigned JavaScript scope.
The configured tsc check passed, but --listFiles showed roots.d.ts shadows roots.js; checking roots.js explicitly to reproduce the actual finding. Baseline has no JavaScript entry; full gate is running.
Reproduced TS2339 at roots.js:94 with an explicit JavaScript type check, then fixed it with a JSDoc union assertion only. Explicit and configured tsc checks, Node syntax, and lint baseline check now pass; existing smoke tests cover both input forms.
The gate has passed workspace clippy, lint checks, standard Rust/C replay tests, no_std tests, and documentation checks. SIMD and language binding checks are next; no baseline entry exists to lower for this TS finding.
SIMD and forced-scalar tests passed, as did C smoke (202 checks) and MATLAB lint. Gate continues through binding tests; aarch64 checks are skipped because that Rust target is absent.
