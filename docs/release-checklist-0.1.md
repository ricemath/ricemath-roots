# Release 0.1.0 dry run

Publication is disabled (`publish = false`). The owner performs publication and
creates the release tag. No publish, tag, push, or remote deployment was run.

## Local checks

Run from the repository root, offline, with at most two Cargo build jobs.

- `nice -n 10 tools/gate.sh`: PASS, exit 0, last line `GATE GREEN`. This includes fixture hashes,
  solver specs, formatting, Clippy with warnings denied, default and host `no_std`
  tests, documentation, and regeneration/comparison of the validation report.
- README doctests: PASS, 9 passed, 0 failed, all nine solver/helper examples.
  Run the following command to obtain artifact paths from Cargo (compatible with
  both conventional and per-crate artifact directories), then invoke rustdoc:

  ```sh
  nice -n 10 python3 - <<'PYTHON'
  import json
  from pathlib import Path
  import subprocess
  build = subprocess.run(
      ['cargo', 'build', '--offline', '--locked', '-j', '2',
       '--message-format=json'], check=True, text=True, capture_output=True)
  artifacts = [json.loads(line) for line in build.stdout.splitlines()]
  files = [Path(f).resolve() for a in artifacts
           if a.get('reason') == 'compiler-artifact'
           for f in a['filenames'] if f.endswith('.rlib')]
  root = next(f for f in files if f.name.startswith('libricemath_roots'))
  cmd = ['rustdoc', '--test', '--edition=2024', 'README.md', '--extern',
         f'ricemath_roots={root}', '--test-args=--test-threads=2']
  for directory in sorted({f.parent for f in files}):
      cmd += ['-L', f'dependency={directory}']
  subprocess.run(cmd, check=True)
  PYTHON
  ```

- `nice -n 10 cargo package --list --offline --allow-dirty`: PASS, 38 files. The
  archive contains only the manifest include set and Cargo-generated metadata. Cargo also supplies its generated
  manifest, original manifest, lockfile, and VCS metadata where applicable.
- `nice -n 10 cargo package --offline --allow-dirty -j 2`: PASS, archive built and
  verified offline (219.6 KiB uncompressed, 50.4 KiB compressed in this run).
  This creates a local package only; byte sizes may vary with VCS metadata.

The embedded check reported `SKIPPED`: `thumbv7em-none-eabihf` is not installed.
An explicit Rust 1.85 toolchain run and the platform matrix were not performed.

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

## crates.io package

The gate step `crates.io package: file list and size` runs `cargo package --list --allow-dirty --offline`
and checks the file list and the size of a gzip tar archive of the listed files. On success it prints one
line in this form:

```text
crates.io package: <count> files, archive <size> bytes
```

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: open the crate settings of `ricemath-roots`, section Trusted Publishing, and add a publisher
   with repository `ricemath/ricemath-roots-rust`, workflow `release.yml` and environment `crates-io`.
2. GitHub: in the repository settings, add the environment `crates-io` with required reviewers.

The build of the package runs after `ricemath-core` is on crates.io.
