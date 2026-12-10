# Contributing

The Go code is a port. The behaviour comes from the Rust crate and spec/ of this repository.
A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

tools/gate.sh runs `gofumpt -l go`, `goimports -l go`, `go vet ./...`, `staticcheck ./...`,
and `golangci-lint run ./...` with go/.golangci.yml.
Each tool must print nothing.

## Fixtures

The files in go/testdata/fixtures are copies of tests/fixtures. The gate checks this.
Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-roots/issues.
