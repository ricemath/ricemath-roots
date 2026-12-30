# Release 0.2.0: order of the tags and checks

This page is for the owner. The preparation row only sets the version 0.2.0 in every package file and
writes this page. It pushes no tag and publishes nothing. The owner runs the commands below.

Plan of the owner (2026-12-18): 0.2.0 goes out first for one pilot library in every language, then
Rust for all libraries, then all other languages.

## Before the first tag

1. `tools/gate.sh` exits 0 and its last line is `GATE GREEN` on the head of `main`.
2. `cargo test --test package_versions` passes: every package file says 0.2.0.
3. `CHANGELOG.md` has a 0.2.0 section for each package, each with "Breaking changes".
4. No tag of this release exists yet: `git tag -l '*0.2.0*'` prints nothing.

## Order of the tags

A tag `v0.2.0` starts three workflows at once: `release.yml` (crates.io), `cpan.yml` (CPAN) and
`c-release.yml` (the C archives on the GitHub release), and `release-ci.yml` (the platform matrix).
Do the steps in this order. Wait for each check to pass before the next step.

| Step | Registry | Tag and command | Check after the release |
| --- | --- | --- | --- |
| 1 | crates.io (Rust) | `git tag v0.2.0 && git push origin v0.2.0` | `cargo search ricemath-roots` shows 0.2.0; in a new folder `cargo add ricemath-roots@0.2.0` and `cargo build` pass |
| 2 | GitHub release (C library archives) | started by the tag of step 1 (`c-release.yml`) | the release `v0.2.0` has the archives and the checksum file; `sha256sum -c` passes |
| 3 | CPAN (Perl) | started by the tag of step 1 (`cpan.yml`) | MetaCPAN shows `Math-RiceMath-Roots-v0.2.0`; `cpanm Math::RiceMath::Roots` installs it |
| 4 | PyPI (Python) | `git tag py-v0.2.0 && git push origin py-v0.2.0` | `pip download pyrmathroots==0.2.0 --no-deps` gets a wheel named `pyrmathroots-0.2.0-...` |
| 5 | npm (JavaScript and TypeScript) | `git tag npm-v0.2.0 && git push origin npm-v0.2.0` | `npm view @ricemath/roots version` prints 0.2.0 |
| 6 | Go module proxy | `git tag go/v0.2.0 && git push origin go/v0.2.0` | `go list -m ricemath.com/roots@v0.2.0` prints the module |

Languages with no registry workflow in this repository: MATLAB and Octave (the package file
`matlab/pkg/DESCRIPTION`), Excel (`excel/package.json`, a private package), Ada (`ada/alire.toml`),
R (`r/DESCRIPTION`), Fortran (`fortran/fpm.toml`) and COBOL (no package file). They have no registry step.
Their check is the version test and the gate. Add a step here when the owner adds a registry for one of them.

## When one registry fails after another has the version

A published version cannot be replaced on crates.io, PyPI, npm or CPAN. Do not delete a tag to try again.

1. Find the failed workflow run and read its error. Fix a cause outside the repository (a token, a
   trusted publisher, a network error) and run the failed job again for the same tag.
2. The publish jobs check the version of the tag against the package file and skip a version that is
   already there. A run again after the fix is safe.
3. If the cause is in the code or in a package file, the version cannot be used again where it is already
   published. Fix it on `main`, raise the version to 0.2.1 in all package files (the version test
   needs all to match), add a CHANGELOG section, and start again from step 1 with the 0.2.1 tags.
4. Where a registry has the version and another does not, write the state in the CHANGELOG
   ("0.2.0 is on crates.io and CPAN; PyPI has 0.2.1") and do not yank the good version unless it is broken.
   Yank (`cargo yank --version 0.2.0 ricemath-roots`, `npm deprecate`, PyPI "yank") only a broken release.
5. Tell the owner of the failure before the next tag.
