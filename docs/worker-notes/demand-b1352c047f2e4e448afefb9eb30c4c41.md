Task ROOTS-NPM-PUBLISH-JOB-SAFE (retry). Plan: fix npm.yml (dry-run on dispatch, publish only on npm-v tag in env npm), cut tools/check_npm_workflow.py under 150 lines (bloat finding), keep gate green (ruff/golangci findings from earlier runs).
Step 1: read npm.yml and current gate output.
- step 3: running tools/gate.sh
