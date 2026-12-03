Implement the Perl catalog and fixture replay within the assigned Perl files.
Read the repository plan, provenance rules, and existing replay formats first.
Start with a failing replay test, add native callback support and helpers, then run focused prove and the full gate.
Leave commits to the launcher and record replay counts and prove timing here.
Read the C catalog ABI, Rust record emitter, route checks, and Python/Node replays; added the initial failing native-runner test.
- 2026-12-03T03:53:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-a1711caf96cb43a684c76eedbc70dd96.md, perl/t/10-replay.t.
Implemented the internal opaque-pointer runner and replay helper with catalog parsing, arithmetic callbacks, error signatures, and O/X checks; native build is ready for focused tests.
