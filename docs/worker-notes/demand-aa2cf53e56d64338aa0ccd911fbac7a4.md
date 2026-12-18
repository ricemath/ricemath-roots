Plan: rewrite release-ci.yml, wheels.yml (keep publish job text), c-release.yml; add docs/ci-template.md.
Env block at top of each file holds library names. No outside workflow, full-sha pins, no macos-13/14.
tests/wheels_manylinux.rs does not exist in this tree; manylinux steps go in the wheels job (docker images).
tools/ is not edited (tools/gate.sh checks the publish text and the pins).
- 2026-12-18T05:31:11Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/worker-notes/demand-aa2cf53e56d64338aa0ccd911fbac7a4.md.
- 2026-12-18T05:32:11Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/worker-notes/demand-aa2cf53e56d64338aa0ccd911fbac7a4.md.
- 2026-12-18T05:33:12Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/worker-notes/demand-aa2cf53e56d64338aa0ccd911fbac7a4.md.
- 2026-12-18T05:34:12Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/worker-notes/demand-aa2cf53e56d64338aa0ccd911fbac7a4.md.
- 2026-12-18T05:35:12Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/worker-notes/demand-aa2cf53e56d64338aa0ccd911fbac7a4.md.
