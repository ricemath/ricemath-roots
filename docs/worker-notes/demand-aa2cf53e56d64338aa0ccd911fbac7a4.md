Plan: rewrite release-ci.yml, wheels.yml (keep publish job text), c-release.yml; add docs/ci-template.md.
Env block at top of each file holds library names. No outside workflow, full-sha pins, no macos-13/14.
tests/wheels_manylinux.rs does not exist in this tree; manylinux steps go in the wheels job (docker images).
tools/ is not edited (tools/gate.sh checks the publish text and the pins).
