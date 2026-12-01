// Package rootscgo calls the Rust root solvers through the C library. It needs
// cgo and target/release/libricemath_roots_capi.a built from capi/ first.
// The pure Go package roots is the default choice.
package rootscgo
