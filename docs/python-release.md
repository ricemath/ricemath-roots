# Releasing pyrmathroots to PyPI

The wheels are built and published by `.github/workflows/wheels.yml` when a `py-v*` tag is pushed.
Nothing is uploaded by a merge or by a branch push.

## Version

The Python version follows the crate version. The first PyPI release is 0.1.1, and its tag is
`py-v0.1.1`.

## One-time setup: the PyPI trusted publisher

Add a trusted publisher on PyPI for the project `pyrmathroots` with these fields:

- PyPI project: `pyrmathroots`
- Owner: `ricemath`
- Repository: `ricemath-roots`
- Workflow: `wheels.yml`
- Environment: `pypi`

The publish job uses this trusted publisher, so no API token or secret is stored in GitHub.

## Release steps

1. Set `version` in `python/pyproject.toml` to the version of the crate in the root `Cargo.toml`
   (the tag must match it: `py-v<version>`). The gate fails when the two versions differ.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `git tag py-v0.1.1 && git push origin py-v0.1.1`.
4. The `publish` job checks that the version equals the tag and that every file in `dist` starts
   with `pyrmathroots-`, then uploads the wheels with `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust crate tags) does not start this workflow.
