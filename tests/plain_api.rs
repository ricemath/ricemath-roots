//! Pins for the plain public calls, including output buffers, in `tests/data/plain_api.tsv`.
//! Float Debug text round trips to the same bits. Generate before a deliberate numerical change
//! with `WRITE_PINS=1`; ordinary tests only read the pins. Host and ARM64 replay the same file.

use core::fmt::Debug;
use num_core::Dual;
use ricemath_roots::*;
use ricemath_roots::{batch::*, polynomial::*, sturm::*, system::*};
use std::collections::BTreeMap;

// not here: batch_kernel: processor-dependent diagnostic text has no numerical result.

/// The call as text, and its result. A buffer that the call fills is part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills out, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// Calls in old that are absent or have another result in new. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn scalar_calls<T: BatchFloat>() -> Vec<(&'static str, String)> {
    let a = T::from_f64(-(713.0 / 1000.0));
    let b = T::from_f64(2317.0 / 1000.0);
    let x0 = T::from_f64(1193.0 / 1000.0);
    let o = Options::<T>::default();
    let f = |x: T| x * x * x - T::from_f64(1713.0 / 1000.0);
    let df = |x: T| (f(x), T::from_f64(3.0) * x * x);
    let ddf = |x: T| (f(x), T::from_f64(3.0) * x * x, T::from_f64(6.0) * x);
    pins! {
        bisect(f, a, b, &o);
        brent(f, a, b, &o);
        toms748(f, a, b, &o);
        chandrupatla(f, a, b, &o);
        itp(f, a, b, &o);
        ridders(f, a, b, &o);
        newton(df, a, b, x0, &o);
        halley(ddf, a, b, x0, &o);
        expand_bracket(f, a, x0, T::from_f64(1713.0 / 1000.0), 17);
        Options::tolerance(&o, x0);
        Options::converged(&o, a, b, x0);
        Options::validate(&o);
        Options::<T>::default();
        Complex::new(x0, a);
        quadratic_roots(T::from_f64(1173.0 / 1000.0), a, -b);
        cubic_roots(T::from_f64(1173.0 / 1000.0), a, -b, x0);
        with(&[Complex::new(T::ZERO, T::ZERO); 3], |out| polynomial_roots(&[a, b, x0, T::ONE], out, &mut [T::ZERO; 64], &o));
        with(&[T::ZERO; 2], |out| polynomial_root_errors(&[a, b, x0], &[Complex::new(x0, a), Complex::new(x0, -a)], out));
        attach_derivative(x0, Dual::new(T::ZERO, [a, b]), T::from_f64(2317.0 / 1000.0));
        with(&[Err(Error::InvalidInput { reason: "unset" }); 2], |out| bisect_batch(|_, xs, ys| { for (x, y) in xs.iter().zip(ys) { *y = f(*x); } }, &[a, a], &[b, b], &o, out));
        with(&[Err(Error::InvalidInput { reason: "unset" }); 2], |out| chandrupatla_batch(|_, xs, ys| { for (x, y) in xs.iter().zip(ys) { *y = f(*x); } }, &[a, a], &[b, b], &o, out));
    }.to_vec()
}

fn system_calls<T: Float>() -> Vec<(&'static str, String)> {
    let mut x = [T::from_f64(1317.0 / 1000.0)];
    let mut work = [T::ZERO; 13];
    let o = SystemOptions::<T>::default();
    let f = |x: &[T], out: &mut [T]| {
        out[0] = x[0] * x[0] - T::from_f64(1713.0 / 1000.0);
        true
    };
    let jac = |x: &[T], out: &mut [T]| {
        out[0] = T::from_f64(2.0) * x[0];
        true
    };
    let r = solve_system(f, &mut x, &o, &mut work).unwrap();
    pins! {
        with(&[T::from_f64(1317.0 / 1000.0)], |out| solve_system(f, out, &o, &mut work));
        with(&[T::from_f64(1317.0 / 1000.0)], |out| solve_system_with_jacobian(f, jac, out, &o, &mut work));
        SystemRoot::x(&r);
        SystemRoot::f(&r);
        SystemOptions::<T>::default();
    }.to_vec()
}

fn integer_calls() -> Vec<(&'static str, String)> {
    let c = [-17, 3, 7];
    let rr = RefinedRoot {
        root: 0.0,
        width: 0.0,
    };
    pins! {
        polynomial_roots_work_len(7);
        work_len(7);
        count_real_roots(&c);
        count_positive_roots(&c);
        count_negative_roots(&c);
        count_real_roots_in(&c, -23, 7, 19, 11);
        count_real_roots_rational(&c, &[3, 7, 11]);
        count_real_roots_in_rational(&c, &[3, 7, 11], -23, 7, 19, 11);
        has_multiple_root(&c);
        sign_changes(&c);
        root_bound(&c);
        with(&[0_i128; 3], |out| square_free_part(&c, out));
        { let mut out = [[0_i128; 31]; 31]; (sturm_sequence(&c, &mut out), out) };
        with(&[(0.0, 0.0); 3], |out| isolate_real_roots(&c, out));
        with(&[rr; 3], |out| refine_real_roots(&c, &[(-(23.0 / 10.0), -(11.0 / 10.0)), ((11.0 / 10.0), (17.0 / 10.0))], 13.0 / 100_000_000_000_000.0, out));
        with(&[rr; 3], |out| real_roots(&c, out));
    }.to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    // Each group has fewer than 80 call lines. The type is part of the key.
    for (kind, calls) in [
        ("f64", scalar_calls::<f64>()),
        ("f32", scalar_calls::<f32>()),
        ("f64", system_calls::<f64>()),
        ("f32", system_calls::<f32>()),
        ("integer", integer_calls()),
    ] {
        for (call, result) in calls {
            let call: Vec<&str> = call.split_whitespace().collect();
            out += &(kind.to_string() + " " + &call.join(" ") + "\t" + &result + "\n");
        }
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    for path in ["Cargo.toml", "wasm/Cargo.toml", "capi/Cargo.toml"] {
        let cargo =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
                .unwrap();
        let libm = cargo
            .lines()
            .find(|line| line.starts_with("libm ="))
            .unwrap();
        assert!(
            libm.contains("\"=0.2.16\""),
            "libm needs =0.2.16 in {path}: {libm}"
        );
        assert!(!libm.contains("force-soft-floats"), "{path}");
    }
}

#[test]
fn uncertain_root_forms_keep_the_plain_values() {
    use num_core::measured::Measured;
    use ricemath_roots::polynomial::{cubic_roots_u, quadratic_roots_u};
    let m = |v: f64| Measured::new(v, 0.01).unwrap(); // exact-ok: test standard deviation
    let q = quadratic_roots_u(m(1.0), m(-3.0), m(2.0)).unwrap();
    assert_eq!(
        q.re[0].value,
        quadratic_roots(1.0, -3.0, 2.0).unwrap().re[0]
    );
    let c = cubic_roots_u(m(1.0), m(0.0), m(0.0), m(-8.0)).unwrap();
    assert_eq!(
        c.re[0].value,
        cubic_roots(1.0, 0.0, 0.0, -8.0).unwrap().re[0]
    );
}
