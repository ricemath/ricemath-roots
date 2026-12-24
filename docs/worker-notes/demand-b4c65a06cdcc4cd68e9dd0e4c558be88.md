# Worker notes: ROOTS-RELEASE-WORKFLOW-AND-REGISTRY-TEXT

- Plan: the only false sentence is docs/perl.md:569 ("It is not on CPAN"). Rewrite it so the cpanm install command comes first and the checkout build second.
- Other named pages (README.md, docs/go.md, go/README.md, go/INSTALL.md, perl/README.md) have no such sentence; they need no change.
- Add tests/registry_text.rs: reads the named pages and asserts no "not on CPAN" or "not published" claim, and that docs/perl.md gives the cpanm command.
- Then run the Rust test and tools/gate.sh (must end GATE GREEN).
- Done: docs/perl.md:569 rewritten; tests/registry_text.rs passes (2 tests, cargo test --offline).
- tools/gate.sh was refused by the permission prompt (twice); not run here. GATE GREEN is not verified.
- Last line: committed the change; gate not run, owner must run tools/gate.sh.
