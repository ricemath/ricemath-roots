# Release 0.1.0 dry run

Publication is disabled (`publish = false`). The owner performs publication and
creates the release tag. No publish, tag, push, or remote deployment was run.

## Local checks

Run from the repository root, offline, with at most two Cargo build jobs.

- `nice -n 10 tools/gate.sh`: pending final run. This includes fixture hashes,
  solver specs, formatting, Clippy with warnings denied, default and host `no_std`
  tests, documentation, and regeneration/comparison of the validation report.
- `nice -n 10 cargo build --offline --locked -j 2`, then
  `nice -n 10 rustdoc --test --edition=2024 README.md --extern ricemath_roots=target/debug/libricemath_roots.rlib -L dependency=target/debug/deps --test-args=--test-threads=2`:
  pending; exercises all nine README Rust examples as doctests.
- `nice -n 10 cargo package --list --offline --allow-dirty`: pending. Review the
  archive list against the manifest include list. Cargo also supplies its generated
  manifest, original manifest, lockfile, and VCS metadata where applicable.
- `nice -n 10 cargo package --offline --allow-dirty -j 2`: pending archive build
  verification; this creates a local package only.

The lockfile's root package version must match the manifest's 0.1.0; regenerate
with `cargo generate-lockfile --offline` when changing that version.
The README's evaluation totals come directly from `docs/validation-report.json`.
Newton and Halley cover fewer rows because catalog derivatives are unavailable for
some problems; expansion totals include the subsequent bisection calls.

## Owner steps before publishing

1. Review the package list, licences, NOTICE, PROVENANCE, changelog, API and report.
   The include list excludes repository tooling, specs, and release documentation;
   use the checkout to run the gate. Packaged examples retain their test fixtures.
2. Verify Rust 1.85 explicitly and run the intended platform matrix. The gate's
   host `no_std` test does not replace an embedded cross-build. Install and check
   `thumbv7em-none-eabihf` if the local gate reports it skipped. Add CI if desired.
3. Add CITATION.cff in the repository root with this complete proposed text:

   ```yaml
   cff-version: 1.2.0
   message: "If you use this software, please cite it using this metadata."
   type: software
   title: ricemath-roots
   version: 0.1.0
   license: MIT OR Apache-2.0
   authors:
     - family-names: Rice
       given-names: Kevin J.
   ```

   No DOI or release date is asserted. The manifest already includes this filename;
   verify that it appears in the package after adding it.
4. Confirm name ownership and registry readiness, then remove `publish = false`
   only when ready. Repeat the gate and package verification on the final content.
5. Publish version 0.1.0 using the owner's normal release process, verify the
   registry package, and create the owner's release tag for the published commit.
