//! The number forms of the C library against docs/number-forms.tsv and the header.
use core::ffi::c_void;
use ricemath_roots_capi::*;

const HEADER: &str = include_str!("../include/ricemath_roots.h");
const LIST: &str = include_str!("../../docs/number-forms.tsv");
const C_LIST: &str = include_str!("../../docs/c-number-forms.tsv");

fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect()
}

#[test]
fn every_form_of_the_list_is_in_the_header_or_has_a_reason() {
    // Given a row of docs/number-forms.tsv, when the C list is read, then the row is there, and each
    // form it names is declared, and each form it leaves out has a reason.
    let plain = rows(LIST);
    let c = rows(C_LIST);
    assert_eq!(plain.len(), c.len());
    for (p, row) in plain.iter().zip(&c) {
        assert_eq!(p[1], row[0]);
        if row[1] == "-" {
            assert!(!row[5].is_empty(), "{}: no reason", row[0]);
            continue;
        }
        for (column, ending) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            let name = format!("{}{ending}(", row[1]);
            let wanted = !matches!(p[column], "-" | "");
            let slot = match ending {
                "_f32" => 2,
                "_ratio" => 3,
                _ => 4,
            };
            if wanted {
                assert!(HEADER.contains(&name), "{name} is missing");
                assert_eq!(row[slot], format!("{}{ending}", row[1]));
            } else if ending != "_f32" {
                assert!(!HEADER.contains(&name), "{name} has no form in the list");
                assert_eq!(row[slot], "-");
            }
        }
    }
}

#[test]
fn no_ratio_type_without_a_ratio_form() {
    // Given no ratio or integer form in the list, when the header is read, then it has no rm_ratio.
    assert!(!HEADER.contains("rm_ratio"));
    assert!(!HEADER.contains("_ratio("));
    assert!(!HEADER.contains("_i64("));
}

unsafe extern "C" fn square_f64(x: f64, _ctx: *mut c_void) -> f64 {
    x * x - 2.0
}
unsafe extern "C" fn square_f32(x: f32, _ctx: *mut c_void) -> f32 {
    x * x - 2.0
}

#[test]
fn f32_form_agrees_with_the_plain_function() {
    // Given the example of the list (x * x - 2 on [0, 2]), when bisect and bisect_f32 run, then the
    // roots agree to f32 precision.
    let mut o = core::mem::MaybeUninit::uninit();
    let mut o32 = core::mem::MaybeUninit::uninit();
    let mut r = core::mem::MaybeUninit::uninit();
    let mut r32 = core::mem::MaybeUninit::uninit();
    // SAFETY: each pointer is valid for one write of its type, and the callbacks do not unwind.
    unsafe {
        assert_eq!(rm_roots_options_default(o.as_mut_ptr()), 0);
        assert_eq!(rm_roots_options_default_f32(o32.as_mut_ptr()), 0);
        let (o, o32) = (o.assume_init(), o32.assume_init());
        let plain = rm_roots_bisect(
            Some(square_f64),
            core::ptr::null_mut(),
            0.0,
            2.0,
            &o,
            r.as_mut_ptr(),
        );
        let form = rm_roots_bisect_f32(
            Some(square_f32),
            core::ptr::null_mut(),
            0.0,
            2.0,
            &o32,
            r32.as_mut_ptr(),
        );
        assert_eq!((plain, form), (0, 0));
        let (r, r32) = (r.assume_init(), r32.assume_init());
        assert!((r.root - f64::from(r32.root)).abs() < 1e-6);
    }
}

#[test]
fn f32_form_rejects_a_value_above_the_f32_range() {
    // Given an endpoint above the f32 range (1e39 becomes infinity), when bisect_f32 runs, then the
    // call answers an error status and no root.
    let mut o = core::mem::MaybeUninit::uninit();
    let mut r = core::mem::MaybeUninit::uninit();
    // SAFETY: each pointer is valid for one write of its type, and the callback does not unwind.
    unsafe {
        assert_eq!(rm_roots_options_default_f32(o.as_mut_ptr()), 0);
        let o = o.assume_init();
        let big = 1e39_f64 as f32;
        assert!(big.is_infinite());
        let status = rm_roots_bisect_f32(
            Some(square_f32),
            core::ptr::null_mut(),
            0.0,
            big,
            &o,
            r.as_mut_ptr(),
        );
        assert_ne!(status, 0);
    }
}
