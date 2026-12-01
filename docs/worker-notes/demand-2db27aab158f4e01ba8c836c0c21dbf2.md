Fix attempt: the diff is 675 lines, budget 400. Compact src/batch.rs, kernel.rs, tests/batch.rs; same behaviour and cases.
Then cargo fmt, focused tests, tools/gate.sh. The check_lints.py reuse digest has nothing for Rust solver code.
- read the files; rewrote the three compactly.
- direct cargo needed approval (not retried); tools/gate.sh ran, fixed its fmt and clippy findings; GATE GREEN.
- last line: 586 lines, still over 400. Reaching 400 needs dropped content or format tricks; asked the owner (NEEDS_OWNER.json).
