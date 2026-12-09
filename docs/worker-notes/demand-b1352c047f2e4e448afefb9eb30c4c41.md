# Worker notes demand-b1352c047f2e4e448afefb9eb30c4c41
- Plan: make npm.yml publish only on npm-v tag from env npm; manual run = dry run.
- Add tools/check_npm_workflow.py with --self-test; wire into tools/gate.sh; run actionlint.
- Fix gate failures from reviews (ruff baseline, Go golangci-lint parallel run) if they reproduce.
