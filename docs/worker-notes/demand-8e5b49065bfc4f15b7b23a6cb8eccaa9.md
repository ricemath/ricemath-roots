I will reproduce the reported TypeScript finding in wasm/js/roots.js.
I will make the smallest type-only correction that preserves runtime behavior and public signatures.
I will compare the lint baseline and run focused checks plus tools/gate.sh.
I will keep all implementation changes within the assigned JavaScript scope.
The configured tsc check passed, but --listFiles showed roots.d.ts shadows roots.js; checking roots.js explicitly to reproduce the actual finding. Baseline has no JavaScript entry; full gate is running.
