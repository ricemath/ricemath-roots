//! Checks of the optional catalog callbacks (`capi/src/catalog.rs`) as a C caller sees them.
//!
//! The shared test catalog (`tests/common/mod.rs`) is not included here: its unused helpers would
//! need a lint exception. The tests check the count and the callbacks through the exported
//! functions only: every index below the count gives a value, the index at the count gives NaN.
#![cfg(feature = "catalog")]

use core::ffi::c_void;
use ricemath_roots_capi::catalog::{
    rm_roots_catalog_f, rm_roots_catalog_f_f32, rm_roots_catalog_len,
};

/// Points where each catalog function is tried; a problem must give a number at one of them.
const POINTS: [f64; 7] = [0.5, 1.0, 1.5, 2.0, 0.25, 3.0, 0.1];

fn value_at(index: u32, x: f64) -> f64 {
    let mut index = index;
    let ctx = (&raw mut index).cast::<c_void>();
    // SAFETY: ctx points to a live, aligned u32 index for the call.
    unsafe { rm_roots_catalog_f(x, ctx) }
}

#[test]
fn catalog_len_is_more_than_one_and_stable() {
    let got = rm_roots_catalog_len();
    assert!(got > 1, "the catalog has more than one problem, got {got}");
    // A second call reads the same initialized catalog.
    assert_eq!(rm_roots_catalog_len(), got);
}

#[test]
fn every_index_below_the_len_gives_a_value() {
    let len = rm_roots_catalog_len();
    for index in 0..len {
        assert!(
            POINTS.iter().any(|&x| !value_at(index, x).is_nan()),
            "index {index} gives NaN at every point"
        );
    }
}

#[test]
fn index_at_the_len_gives_nan() {
    let len = rm_roots_catalog_len();
    let mut index = len;
    let ctx = (&raw mut index).cast::<c_void>();
    for x in POINTS {
        assert!(value_at(len, x).is_nan(), "index {len} at {x}");
    }
    for x in [0.5_f32, 1.0, 2.0] {
        // SAFETY: ctx points to a live, aligned u32 index for the call.
        let got32 = unsafe { rm_roots_catalog_f_f32(x, ctx) };
        assert!(got32.is_nan(), "f32 index {len} at {x}");
    }
}
