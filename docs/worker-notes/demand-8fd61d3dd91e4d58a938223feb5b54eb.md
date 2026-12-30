Plan: add tools/gate_scope.py (text from packet), splice block into tools/gate.sh after cd line, add Rust test in tests/, changelog line. No full gate run.
12:06:01 wrote gate_scope.py; running self-test
12:06:33 self-test ok, bash -n ok, sh -n fails on base too; running cargo test gate_scope
