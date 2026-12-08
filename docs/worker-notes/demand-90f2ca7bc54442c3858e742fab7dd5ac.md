Plan: kill the 15 listed mutants with boundary tests (private fns: cfg(test) modules; public: tests/mutants_12_src_mod_kernel.rs).
Equivalent ones go to docs/mutants/12-src-mod-kernel.md. Then run cargo mutants and tools/gate.sh.
- 2026-12-08T21:15:04Z launcher: no commit for 61 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:16:07Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:17:10Z launcher: no commit for 60 s; 248 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:18:12Z launcher: no commit for 60 s; 309 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:19:14Z launcher: no commit for 60 s; 372 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:20:18Z launcher: no commit for 60 s; 435 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:21:20Z launcher: no commit for 60 s; 497 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:22:24Z launcher: no commit for 60 s; 561 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
- 2026-12-08T21:23:30Z launcher: no commit for 62 s; 627 s elapsed. Files changed so far: docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md.
wrote simd kernel-selection test; first mutants run timed out in foreground; rerunning in background.
wrote docs/mutants table (9 equivalent, 6 killed with simd); waiting for mutants runs, then gate.
- 2026-12-08T21:25:34Z launcher: no commit for 61 s; 751 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:26:35Z launcher: no commit for 60 s; 812 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:27:37Z launcher: no commit for 61 s; 875 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:28:39Z launcher: no commit for 60 s; 936 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:29:40Z launcher: no commit for 60 s; 998 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:30:45Z launcher: no commit for 62 s; 1063 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:31:50Z launcher: no commit for 60 s; 1127 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:32:54Z launcher: no commit for 61 s; 1191 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
- 2026-12-08T21:34:02Z launcher: no commit for 63 s; 1259 s elapsed. Files changed so far: docs/mutants/12-src-mod-kernel.md, docs/worker-notes/demand-90f2ca7bc54442c3858e742fab7dd5ac.md, tests/mutants_12_src_mod_kernel.rs.
mutants_7 already catches simd ones with the feature; added qemu check for 20:55 to our file, fixed counts; verifying with our file alone.
