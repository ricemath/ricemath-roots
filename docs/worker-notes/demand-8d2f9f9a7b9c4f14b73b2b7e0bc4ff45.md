# Worker notes
Plan: set every current package version to 0.1.1 (Cargo, locks, pyproject, language folders, docs, gate wheel name),
add a gate step (with self-test) that fails when pyproject differs from root Cargo.toml, update docs/python-release.md.
Keep history text and vendored ricemath-core (another project) at 0.1.0. No CITATION.cff or excel/ exists here.
