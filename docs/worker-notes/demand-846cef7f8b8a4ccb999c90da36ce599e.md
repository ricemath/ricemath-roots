Plan: fix post-check finding new-root-file (untracked target-gate.log, a stray gate log).
Move it into target/ (ignored; no path names it), re-check the version criteria, run tools/gate.sh.
- 2026-12-09T03:26:10Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-846cef7f8b8a4ccb999c90da36ce599e.md.
- 2026-12-09T03:27:10Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-846cef7f8b8a4ccb999c90da36ce599e.md.
- 2026-12-09T03:28:10Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-846cef7f8b8a4ccb999c90da36ce599e.md.
- done: log is now target/target-gate.log (ignored); tools/gate.sh exit 0, GATE GREEN; both lock files pass --locked. Nothing remains.
