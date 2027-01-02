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

fn plain_bisect(b: f64) -> (i32, RmRootsResult<f64>) {
    let mut o = RmRootsOptions::<f64>::default();
    let mut r = RmRootsResult::<f64>::default();
    let o_ptr: *mut RmRootsOptions<f64> = &raw mut o;
    // SAFETY: both pointers are valid for the call, and the callback does not unwind.
    // SAFETY: `o_ptr` is valid for one write.
    let s = unsafe { rm_roots_options_default(o_ptr) };
    assert_eq!(s, 0);
    // SAFETY: the pointers are valid for the call and the callback does not unwind.
    let status = unsafe {
        rm_roots_bisect(
            Some(square_f64),
            core::ptr::null_mut(),
            0.0,
            b,
            &raw const o,
            &raw mut r,
        )
    };
    (status, r)
}

fn f32_bisect(b: f32) -> (i32, RmRootsResult<f32>) {
    let mut o = RmRootsOptions::<f32>::default();
    let mut r = RmRootsResult::<f32>::default();
    let o_ptr: *mut RmRootsOptions<f32> = &raw mut o;
    // SAFETY: both pointers are valid for the call, and the callback does not unwind.
    // SAFETY: `o_ptr` is valid for one write.
    let s = unsafe { rm_roots_options_default_f32(o_ptr) };
    assert_eq!(s, 0);
    // SAFETY: the pointers are valid for the call and the callback does not unwind.
    let status = unsafe {
        rm_roots_bisect_f32(
            Some(square_f32),
            core::ptr::null_mut(),
            0.0,
            b,
            &raw const o,
            &raw mut r,
        )
    };
    (status, r)
}

#[test]
fn f32_form_agrees_with_the_plain_function() {
    // Given the example of the list (x * x - 2 on [0, 2]), when bisect and bisect_f32 run, then the
    // roots agree to f32 precision.
    let (plain, r) = plain_bisect(2.0);
    let (form, r32) = f32_bisect(2.0);
    assert_eq!((plain, form), (0, 0));
    assert!((r.root - f64::from(r32.root)).abs() < 1e-6);
}

#[test]
fn f32_form_rejects_a_value_above_the_f32_range() {
    // Given an endpoint above the f32 range (infinity as float), when bisect_f32 runs, then the call
    // answers an error status.
    let big = f32::INFINITY;
    let (status, _) = f32_bisect(big);
    assert_ne!(status, 0);
}
