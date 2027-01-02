# One lint script for the languages other than Rust and Python.
step "Lint: tools/lint.sh --all"
sh tools/lint.sh --all
