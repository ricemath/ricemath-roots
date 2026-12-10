// Package rootscgo calls the Rust solvers via cgo and target/release/libricemath_roots_capi.a; pure Go roots is the default.
//
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in the go/ folder. It does not work from the module cache.
package rootscgo
