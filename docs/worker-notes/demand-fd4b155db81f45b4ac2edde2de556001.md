# Notes: ROOTS-NPM-PACKAGE-METADATA

- Plan: point repository/homepage/bugs in root Cargo.toml, member Cargo.toml and wasm/js/package.json at ricemath/ricemath-roots.
- Add repository, homepage, bugs, keywords, author, version checks and tarball name check to wasm/tests/package.mjs.
- Run node --test wasm/tests/package.mjs, then tools/gate.sh.
