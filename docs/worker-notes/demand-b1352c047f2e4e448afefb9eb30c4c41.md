Task ROOTS-NPM-PUBLISH-JOB-SAFE (retry). Plan: fix npm.yml (dry-run on dispatch, publish only on npm-v tag in env npm), cut tools/check_npm_workflow.py under 150 lines (bloat finding), keep gate green (ruff/golangci findings from earlier runs).
Step 1: read npm.yml and current gate output.
- step 3: running tools/gate.sh
- step 4: checker now ruff-clean and under budget; gate.sh failed only on ruff baseline (my file); rerunning gate
- 2026-12-09T05:55:29Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T05:56:30Z launcher: no commit for 61 s; 244 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T05:57:32Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T05:58:34Z launcher: no commit for 60 s; 368 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T05:59:37Z launcher: no commit for 60 s; 431 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T06:00:38Z launcher: no commit for 60 s; 492 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T06:01:39Z launcher: no commit for 60 s; 553 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T06:02:41Z launcher: no commit for 60 s; 615 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T06:03:46Z launcher: no commit for 62 s; 680 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-b1352c047f2e4e448afefb9eb30c4c41.md, tools/check_npm_workflow.py, wasm/js/package.json, wasm/tests/package.mjs.
