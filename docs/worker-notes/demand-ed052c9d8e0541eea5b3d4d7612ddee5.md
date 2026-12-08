# demand-ed052c9d notes
Task: kernel_selection_obeys_override_in_a_fresh_process fails under qemu-user cross runs.
Cause: child process spawned directly via current_exe; binfmt qemu lacks -L sysroot so loader is missing.
Plan: spawn the child through the cargo target runner (CARGO_TARGET_<TRIPLE>_RUNNER) when set; test-only change.
- edited test: added fresh_process_command using CARGO_TARGET_<ARCH>*_RUNNER; running host tests
- host test passes; trying s390x cross run
- reproduced s390x failure on base test; fix passes s390x, aarch64, riscv64 under qemu-user; running gate
- 2026-12-08T02:50:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:51:39Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:52:39Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:53:40Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:54:40Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:55:42Z launcher: no commit for 61 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:56:42Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:57:44Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- 2026-12-08T02:58:45Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- gate running (long); waiting
- 2026-12-08T03:00:17Z launcher: no commit for 60 s; 728 s elapsed. Files changed so far: docs/worker-notes/demand-ed052c9d8e0541eea5b3d4d7612ddee5.md, tests/mutants_7_brent_kernel.rs.
- gate GREEN (rc 0). Done: test-only fix in tests/mutants_7_brent_kernel.rs (fresh_process_command).
