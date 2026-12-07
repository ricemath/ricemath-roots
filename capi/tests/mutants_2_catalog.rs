//! Checks of the optional catalog callbacks (`capi/src/catalog.rs`) as a C caller sees them.
//!
//! The count that `rm_roots_catalog_len` gives and the values that the callbacks give for each
//! index are compared with the shared test catalog (`tests/common/mod.rs`) for the same input.
#![cfg(feature = "catalog")]

#[path = "../../tests/common/mod.rs"]
#[expect(
    dead_code,
    reason = "these tests use only the catalog list of the shared test helpers"
)]
mod common;

use core::ffi::c_void;
use ricemath_roots_capi::catalog::{
    rm_roots_catalog_f, rm_roots_catalog_f_f32, rm_roots_catalog_fd2, rm_roots_catalog_len,
};

#[test]
fn catalog_len_is_the_count_of_the_shared_catalog() {
    let expected = common::catalog().len();
    assert!(expected > 1, "the shared catalog has more than one problem");
    let got = rm_roots_catalog_len();
    assert_eq!(usize::try_from(got).ok(), Some(expected));
    // A second call reads the same initialized catalog.
    assert_eq!(rm_roots_catalog_len(), got);
}

#[test]
fn callbacks_at_every_index_match_the_shared_catalog() {
    let problems = common::catalog();
    let len = rm_roots_catalog_len();
    assert_eq!(usize::try_from(len).ok(), Some(problems.len()));
    for (i, p) in problems.iter().enumerate() {
        let mut index = u32::try_from(i).unwrap_or(u32::MAX);
        let ctx = (&raw mut index).cast::<c_void>();
        let x = f64::midpoint(p.a, p.b);
        // SAFETY: ctx points to a live, aligned u32 index for the call.
        let got = unsafe { rm_roots_catalog_f(x, ctx) };
        assert_eq!(got.to_bits(), p.f(x).to_bits(), "{} at {x}", p.id);
        let (mut v, mut d1, mut d2) = (0.0_f64, 0.0_f64, 0.0_f64);
        // SAFETY: ctx is a live u32 index; the outputs are live, aligned and writable.
        unsafe { rm_roots_catalog_fd2(x, ctx, &raw mut v, &raw mut d1, &raw mut d2) };
        assert_eq!(v.to_bits(), p.f(x).to_bits(), "{} value", p.id);
        assert_eq!(
            d1.to_bits(),
            p.d1(x).unwrap_or(f64::NAN).to_bits(),
            "{} d1",
            p.id
        );
        assert_eq!(
            d2.to_bits(),
            p.d2(x).unwrap_or(f64::NAN).to_bits(),
            "{} d2",
            p.id
        );
    }
}

#[test]
fn index_at_the_catalog_len_gives_nan() {
    let mut index = rm_roots_catalog_len();
    let ctx = (&raw mut index).cast::<c_void>();
    // SAFETY: ctx points to a live, aligned u32 index for the call.
    let got = unsafe { rm_roots_catalog_f(0.5, ctx) };
    assert!(got.is_nan());
    // SAFETY: ctx points to a live, aligned u32 index for the call.
    let got32 = unsafe { rm_roots_catalog_f_f32(0.5, ctx) };
    assert!(got32.is_nan());
    let mut last = index - 1;
    let ctx = (&raw mut last).cast::<c_void>();
    // SAFETY: ctx points to a live, aligned u32 index for the call.
    let got = unsafe { rm_roots_catalog_f(0.5, ctx) };
    let p = &common::catalog()[usize::try_from(last).unwrap_or(usize::MAX)];
    assert_eq!(got.to_bits(), p.f(0.5).to_bits(), "{}", p.id);
}
