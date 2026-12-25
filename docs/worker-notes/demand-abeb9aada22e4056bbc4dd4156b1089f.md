# Worker notes demand-abeb9aada22e4056bbc4dd4156b1089f
Plan: add /benches/** to Cargo.toml include; add tools/check_package_files.py (tomllib, self-test); call from tools/gate.sh; one CHANGELOG line.
Check: cargo package --list --offline, then focused test only (no full gate).
- 08:03 edits done; running package list + checker
- final: package list check and self-test pass; full gate not run (time limit). Committed 4ccb0ba5.
