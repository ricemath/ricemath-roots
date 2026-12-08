# Worker notes demand-9df8d3fa
- Plan: read AGENTS.md, tests/common/replay.rs and how capi includes it; write capi/tests/mutants_4_replay.rs that drives replay helpers; document equivalents in docs/mutants/capi-4-replay.md.
- Why: 142 mutants in the replay helper survive in the capi package.
- Found: read_fixture panics in capi (no capi/tests/fixtures), so only bisection_bound, read_fixture->vec![] and replay line 298 are reachable; rest documented as equivalent (unreachable).
- Tests pass, clippy and fmt clean; starting the cargo mutants run in the background.
- Doc written (12 killed, 130 unreachable). Waiting for the mutants run, then gate.
- 2026-12-08T01:09:08Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/tests/mutants_4_replay.rs, docs/mutants/capi-4-replay.md, docs/worker-notes/demand-9df8d3fa3b4a4b1cb662dd9b0942962f.md.
- 2026-12-08T01:10:09Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: capi/tests/mutants_4_replay.rs, docs/mutants/capi-4-replay.md, docs/worker-notes/demand-9df8d3fa3b4a4b1cb662dd9b0942962f.md.
- 2026-12-08T01:11:11Z launcher: no commit for 61 s; 335 s elapsed. Files changed so far: capi/tests/mutants_4_replay.rs, docs/mutants/capi-4-replay.md, docs/worker-notes/demand-9df8d3fa3b4a4b1cb662dd9b0942962f.md.
- 2026-12-08T01:12:12Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: capi/tests/mutants_4_replay.rs, docs/mutants/capi-4-replay.md, docs/worker-notes/demand-9df8d3fa3b4a4b1cb662dd9b0942962f.md.
