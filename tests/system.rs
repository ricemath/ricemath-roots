//! Systems of nonlinear equations: reference roots from `tools/oracle/gen_systems.py` (mpmath,
//! 50 digits, shares no code with the crate), invalid inputs, stop reasons.

#![allow(clippy::cast_precision_loss, clippy::needless_pass_by_value, reason = "test indices are small")]
use ricemath_roots::Error;
use ricemath_roots::system::{
    MAX_UNKNOWNS, SystemOptions, SystemStop, solve_system, solve_system_with_jacobian, work_len,
};

const DATA: &str = include_str!("systems_data/systems.tsv");

struct Case {
    x0: Vec<f64>,
    data: Vec<f64>,
    root: Vec<f64>,
}

fn floats(s: &str) -> Vec<f64> {
    s.split(';')
        .filter(|t| !t.is_empty() && *t != "none")
        .map(|t| t.parse().expect("float"))
        .collect()
}

fn case(name: &str) -> Case {
    let line = DATA
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .expect("case in the data file");
    let c: Vec<&str> = line.split('\t').collect();
    Case {
        x0: floats(c.get(2).expect("x0")),
        data: floats(c.get(3).expect("data")),
        root: floats(c.get(4).expect("root")),
    }
}

fn v(s: &[f64], i: usize) -> f64 {
    s.get(i).copied().unwrap_or(f64::NAN)
}

fn set(s: &mut [f64], i: usize, val: f64) {
    if let Some(e) = s.get_mut(i) {
        *e = val;
    }
}

fn max_err(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |m, (p, q)| m.max((p - q).abs()))
}

fn work(n: usize) -> Vec<f64> {
    vec![0.0; work_len(n)]
}

fn rosenbrock(x: &[f64], out: &mut [f64]) -> bool {
    set(out, 0, 10.0 * (v(x, 1) - v(x, 0) * v(x, 0)));
    set(out, 1, 1.0 - v(x, 0));
    true
}

fn rosenbrock_jac(x: &[f64], out: &mut [f64]) -> bool {
    out.copy_from_slice(&[-20.0 * v(x, 0), 10.0, -1.0, 0.0]);
    true
}

fn powell(x: &[f64], out: &mut [f64]) -> bool {
    set(out, 0, v(x, 0) + 10.0 * v(x, 1));
    set(out, 1, 5.0_f64.sqrt() * (v(x, 2) - v(x, 3)));
    set(out, 2, (v(x, 1) - 2.0 * v(x, 2)).powi(2));
    set(out, 3, 10.0_f64.sqrt() * (v(x, 0) - v(x, 3)).powi(2));
    true
}

const N_BVP: usize = 10;

fn boundary(x: &[f64], out: &mut [f64]) -> bool {
    let h = 1.0 / (N_BVP as f64 + 1.0);
    for i in 0..N_BVP {
        let left = if i == 0 { 0.0 } else { v(x, i - 1) };
        let right = if i + 1 == N_BVP { 0.0 } else { v(x, i + 1) };
        let t = (i as f64 + 1.0) * h;
        let w = v(x, i) + t + 1.0;
        set(
            out,
            i,
            2.0 * v(x, i) - left - right + h * h * w * w * w / 2.0,
        );
    }
    true
}

fn boundary_jac(x: &[f64], out: &mut [f64]) -> bool {
    let h = 1.0 / (N_BVP as f64 + 1.0);
    out.fill(0.0);
    for i in 0..N_BVP {
        let t = (i as f64 + 1.0) * h;
        let w = v(x, i) + t + 1.0;
        set(out, i * N_BVP + i, 2.0 + 1.5 * h * h * w * w);
        if i > 0 {
            set(out, i * N_BVP + i - 1, -1.0);
        }
        if i + 1 < N_BVP {
            set(out, i * N_BVP + i + 1, -1.0);
        }
    }
    true
}

fn circle(x: &[f64], out: &mut [f64]) -> bool {
    set(out, 0, v(x, 0) * v(x, 0) + v(x, 1) * v(x, 1) - 4.0);
    set(out, 1, v(x, 0) * v(x, 1) - 1.0);
    true
}

fn circle_jac(x: &[f64], out: &mut [f64]) -> bool {
    out.copy_from_slice(&[2.0 * v(x, 0), 2.0 * v(x, 1), v(x, 1), v(x, 0)]);
    true
}

fn linear_fn(c: &Case) -> impl Fn(&[f64], &mut [f64]) -> bool + '_ {
    move |x, out| {
        for i in 0..4 {
            let s: f64 = (0..4).map(|j| v(&c.data, i * 4 + j) * v(x, j)).sum();
            set(out, i, s - v(&c.data, 16 + i));
        }
        true
    }
}

// Given a linear system and its exact Jacobian, When solved, Then one Newton step reaches the
// root: one iteration, 5 calls of f (start, one trial; the Jacobian is not counted).
#[test]
fn linear_system_in_one_newton_step() {
    let c = case("linear4");
    let mut x = c.x0.clone();
    let a = c.data.clone();
    let r = solve_system_with_jacobian(
        linear_fn(&c),
        |_, out| {
            out.copy_from_slice(a.get(..16).expect("matrix"));
            true
        },
        &mut x,
        &SystemOptions::default(),
        &mut work(4),
    )
    .expect("solves");
    assert_eq!(r.stop, SystemStop::Residual);
    assert_eq!(r.iterations, 1);
    assert_eq!(r.evaluations, 2);
    assert_eq!(r.jacobian_evaluations, 1);
    assert!(max_err(&x, &c.root) < 1e-13);
    assert!(r.condition > 1.0 && r.condition < 10.0);
    assert!(max_err(r.x(), &x) == 0.0 && r.f().len() == 4);
}

// Given the same system with a difference Jacobian, When solved, Then the root agrees.
#[test]
fn linear_system_with_difference_jacobian() {
    let c = case("linear4");
    let mut x = c.x0.clone();
    let r = solve_system(
        linear_fn(&c),
        &mut x,
        &SystemOptions::default(),
        &mut work(4),
    )
    .expect("solves");
    assert_eq!(r.stop, SystemStop::Residual);
    assert!(r.iterations <= 4, "{}", r.iterations);
    assert!(max_err(&x, &c.root) < 1e-9);
}

// Given the Rosenbrock function as a system, Then both Jacobians reach the root (1, 1).
#[test]
fn rosenbrock_as_a_system() {
    let c = case("rosenbrock");
    let mut x = c.x0.clone();
    let r = solve_system(rosenbrock, &mut x, &SystemOptions::default(), &mut work(2)).expect("fd");
    assert_eq!(r.stop, SystemStop::Residual);
    assert!(max_err(&x, &c.root) < 1e-9);
    let mut y = c.x0.clone();
    let r = solve_system_with_jacobian(
        rosenbrock,
        rosenbrock_jac,
        &mut y,
        &SystemOptions::default(),
        &mut work(2),
    )
    .expect("analytic");
    assert_eq!(r.stop, SystemStop::Residual);
    assert!(max_err(&y, &c.root) < 1e-9);
}

// Given the Powell singular function (the Jacobian is singular at the root, so convergence is
// linear and slow), Then the run needs many iterations and still ends near the root 0.
#[test]
fn powell_singular_function_is_slow() {
    let c = case("powell_singular");
    let mut x = c.x0.clone();
    let mut o = SystemOptions::default();
    o.f_tol = 1e-8;
    let r = solve_system(powell, &mut x, &o, &mut work(4)).expect("solves");
    assert!(
        matches!(r.stop, SystemStop::Residual | SystemStop::Step),
        "{:?}",
        r.stop
    );
    assert!(r.iterations > 15, "{}", r.iterations);
    assert!(max_err(&x, &c.root) < 1e-2);
}

// Given the boundary value problem with 10 unknowns, Then both Jacobians give the root of the
// oracle, and the difference Jacobian uses the 10 extra calls per Jacobian.
#[test]
fn boundary_problem_with_ten_unknowns() {
    let c = case("boundary10");
    let mut x = c.x0.clone();
    let r = solve_system(boundary, &mut x, &SystemOptions::default(), &mut work(10)).expect("fd");
    assert_eq!(r.stop, SystemStop::Residual);
    assert!(max_err(&x, &c.root) < 1e-9);
    let mut y = c.x0.clone();
    let ra = solve_system_with_jacobian(
        boundary,
        boundary_jac,
        &mut y,
        &SystemOptions::default(),
        &mut work(10),
    )
    .expect("analytic");
    assert_eq!(ra.stop, SystemStop::Residual);
    assert!(max_err(&y, &c.root) < 1e-9);
    assert!(max_err(&x, &y) < 1e-9);
    assert!(r.evaluations > ra.evaluations);
}

// Given the example of two equations, Then both Jacobians give the same root as the oracle.
#[test]
fn two_equations_analytic_and_difference_agree() {
    let c = case("circle_hyperbola");
    let mut x = c.x0.clone();
    solve_system(circle, &mut x, &SystemOptions::default(), &mut work(2)).expect("fd");
    let mut y = c.x0.clone();
    solve_system_with_jacobian(
        circle,
        circle_jac,
        &mut y,
        &SystemOptions::default(),
        &mut work(2),
    )
    .expect("analytic");
    assert!(max_err(&x, &c.root) < 1e-9);
    assert!(max_err(&y, &c.root) < 1e-9);
    assert!(max_err(&x, &y) < 1e-9);
}

// Given F = x^2 + 1 (no real root), Then the run ends with no progress, not with a success.
#[test]
fn system_without_a_root_ends_with_no_progress() {
    let c = case("no_root");
    assert_eq!(c.root.len(), 0);
    let mut x = c.x0.clone();
    let r = solve_system(
        |x: &[f64], out: &mut [f64]| {
            set(out, 0, v(x, 0) * v(x, 0) + 1.0);
            true
        },
        &mut x,
        &SystemOptions::default(),
        &mut work(1),
    )
    .expect("runs");
    assert_eq!(r.stop, SystemStop::NoProgress);
    assert!(r.residual >= 1.0);
}

// Given a function that refuses x > 5, When solved from 0.1 (the first Newton step goes to 10),
// Then the refused step shrinks the trust region and the root sqrt(2) is found.
#[test]
fn refused_points_shrink_the_step() {
    let mut x = [0.1_f64];
    let mut refused = 0;
    let r = solve_system(
        |x: &[f64], out: &mut [f64]| {
            if v(x, 0) > 5.0 {
                refused += 1;
                return false;
            }
            set(out, 0, v(x, 0) * v(x, 0) - 2.0);
            true
        },
        &mut x,
        &SystemOptions::default(),
        &mut work(1),
    )
    .expect("runs");
    assert_eq!(r.stop, SystemStop::Residual);
    assert!((v(&x, 0) - 2.0_f64.sqrt()).abs() < 1e-9);
    assert!(refused > 0);
}

// Given f32, Then the same function works with a looser tolerance.
#[test]
fn works_in_f32() {
    let mut x = [2.0_f32, 0.5];
    let mut w = vec![0.0_f32; work_len(2)];
    let r = solve_system(
        |x: &[f32], out: &mut [f32]| {
            out.copy_from_slice(&[
                x.first().copied().unwrap_or(0.0).powi(2)
                    + x.get(1).copied().unwrap_or(0.0).powi(2)
                    - 4.0,
                x.first().copied().unwrap_or(0.0) * x.get(1).copied().unwrap_or(0.0) - 1.0,
            ]);
            true
        },
        &mut x,
        &SystemOptions::default(),
        &mut w,
    )
    .expect("runs");
    assert!(matches!(r.stop, SystemStop::Residual | SystemStop::Step));
    assert!((x.first().copied().unwrap_or(0.0) - 1.931_851_7).abs() < 1e-3);
}

// Given a call limit of 11 (start and one difference Jacobian), Then the run ends with EvaluationLimit and a counted number of calls.
#[test]
fn call_limit_is_reported() {
    let c = case("boundary10");
    let mut x = c.x0.clone();
    let mut o = SystemOptions::default();
    o.max_evals = 11;
    let r = solve_system(boundary, &mut x, &o, &mut work(10)).expect("runs");
    assert_eq!(r.stop, SystemStop::EvaluationLimit);
    assert!(r.evaluations <= 11);
}

fn bad<T: core::fmt::Debug>(r: Result<T, Error<f64>>) {
    assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
}

// Given one invalid value for each limited argument, Then each gives InvalidInput.
#[test]
fn invalid_inputs_give_errors() {
    let id = |x: &[f64], out: &mut [f64]| {
        out.copy_from_slice(x);
        true
    };
    let o = SystemOptions::default();
    bad(solve_system(id, &mut [], &o, &mut work(1)));
    let mut big = vec![1.0; MAX_UNKNOWNS + 1];
    bad(solve_system(
        id,
        &mut big,
        &o,
        &mut vec![0.0; work_len(MAX_UNKNOWNS + 1)],
    ));
    bad(solve_system(
        id,
        &mut [1.0, 1.0],
        &o,
        &mut vec![0.0; work_len(2) - 1],
    ));
    bad(solve_system(id, &mut [f64::NAN], &o, &mut work(1)));
    for mutate in [
        |o: &mut SystemOptions<'_, f64>| o.f_tol = -1.0,
        |o: &mut SystemOptions<'_, f64>| o.x_tol = f64::NAN,
        |o: &mut SystemOptions<'_, f64>| o.max_evals = 0,
    ] {
        let mut o = SystemOptions::default();
        mutate(&mut o);
        bad(solve_system(id, &mut [1.0], &o, &mut work(1)));
    }
    let mut o = SystemOptions::default();
    o.scale = Some(&[1.0, 1.0]);
    bad(solve_system(id, &mut [1.0], &o, &mut work(1)));
    o.scale = Some(&[0.0]);
    bad(solve_system(id, &mut [1.0], &o, &mut work(1)));
    let mut o = SystemOptions::default();
    o.step = Some(&[-1.0]);
    bad(solve_system(id, &mut [1.0], &o, &mut work(1)));
    bad(solve_system(
        |_: &[f64], _: &mut [f64]| false,
        &mut [1.0],
        &SystemOptions::default(),
        &mut work(1),
    ));
    let nan = solve_system(
        |_: &[f64], out: &mut [f64]| {
            set(out, 0, f64::NAN);
            true
        },
        &mut [1.0],
        &SystemOptions::default(),
        &mut work(1),
    );
    assert!(matches!(nan, Err(Error::NonFiniteValue { .. })));
}

// Given 50 unknowns, Then the largest size works: x_i^3 = i.
#[test]
fn fifty_unknowns() {
    let mut x = vec![1.0_f64; 50];
    let r = solve_system(
        |x: &[f64], out: &mut [f64]| {
            for (i, (o, &xi)) in out.iter_mut().zip(x).enumerate() {
                *o = xi * xi * xi - (i as f64 + 1.0);
            }
            true
        },
        &mut x,
        &SystemOptions::default(),
        &mut work(50),
    )
    .expect("runs");
    assert_eq!(r.stop, SystemStop::Residual);
    assert!((v(&x, 49) - 50.0_f64.cbrt()).abs() < 1e-8);
}
