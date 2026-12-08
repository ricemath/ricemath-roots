# demand-ed052c9d notes
Task: kernel_selection_obeys_override_in_a_fresh_process fails under qemu-user cross runs.
Cause: child process spawned directly via current_exe; binfmt qemu lacks -L sysroot so loader is missing.
Plan: spawn the child through the cargo target runner (CARGO_TARGET_<TRIPLE>_RUNNER) when set; test-only change.
- edited test: added fresh_process_command using CARGO_TARGET_<ARCH>*_RUNNER; running host tests
- host test passes; trying s390x cross run
- reproduced s390x failure on base test; fix passes s390x, aarch64, riscv64 under qemu-user; running gate
