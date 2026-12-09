# Notes: ROOTS-NPM-PACKAGE-METADATA

- Done: root Cargo.toml repository points at ricemath/ricemath-roots. Member Cargo.toml files had no old name.
- Done: wasm/js/package.json has new repository, homepage, bugs, keywords; version already 0.1.1.
- Done: wasm/tests/package.mjs has a metadata test and a tarball text check for ricemath-roots-rust.
- Test run: the new metadata test passes. The build test fails because cargo is not on PATH in the bash environment.
- Retry with PATH set to the cargo bin: the call was refused for approval. Not retried further.
- Gate: tools/gate.sh call was refused for approval. Not run. GATE GREEN not verified.
- Last line: stopping here. Owner must run node --test wasm/tests/package.mjs and tools/gate.sh.
