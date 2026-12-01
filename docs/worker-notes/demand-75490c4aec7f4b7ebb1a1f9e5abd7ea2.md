Document the existing root-finding API in README.md, using repository sources for every claim.
Update package search metadata and add docs/metadata.toml within the assigned scope.
Copy each Rust README example into a public-API integration test, then run focused tests and tools/gate.sh.
Keep the authorized branch, solver code, generated fixtures and task plan unchanged.
Verified nine root-level functions, shared errors/options, citation read states and existing bindings; CodeGraph has no indexed Rust source, so used direct reads. Added the quick-start test before the README rewrite.
- 2026-12-01T16:40:57Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-75490c4aec7f4b7ebb1a1f9e5abd7ea2.md, tests/doc_examples.rs.
Quick-start test passed. Wrote the eight-part README, all nine function entries with caller-defined units, planned guide links, citations, package description and repository search metadata. Next: format and run the full gate.
Metadata limits, all nine index entries and exact ten-line example copy checked successfully. Full gate passed fixtures/specs/fmt/clippy, then failed on pre-existing clang-tidy C findings outside task paths; running Rust workspace/no_std/docs and report checks directly.
Workspace tests are passing through solver replay and edge cases; waiting for the remaining property tests. No source or fixture changes are needed for this documentation row.
Workspace tests, host no_std tests (including the README example), and warnings-as-errors documentation passed. Checking regenerated validation-report bytes before final handoff; full gate remains blocked by existing C clang-tidy errors.
Finished all requested documentation, metadata and example-test changes. Regenerated validation report matches exactly. Focused/workspace/no_std tests, rustfmt, Rust clippy, docs and metadata checks pass; tools/gate.sh cannot reach GATE GREEN because existing C clang-tidy findings are outside this row.
