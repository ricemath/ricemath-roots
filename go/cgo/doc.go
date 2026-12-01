// Package rootscgo calls the Rust root solvers through the C library. It needs cgo
// and target/release/libricemath_roots_capi.a; the pure Go package roots is the default.
package rootscgo
