//! Roots of small systems of nonlinear equations: `F(x) = 0` with `n` equations and `n` unknowns.
//!
//! [`solve_system`] uses a forward difference Jacobian; [`solve_system_with_jacobian`] takes the
//! Jacobian from the caller. Both are generic over [`Float`] (`f32` and `f64`), allocate nothing
//! and take their work memory from the caller: `work` has [`work_len`]`(n)` elements, `1 <= n <=`
//! [`MAX_UNKNOWNS`]. All math goes through `libm` by the [`Float`] trait.
//!
//! Method (Powell's dogleg step with Broyden updates, written from the description in the task
//! text; no other source code was read):
//!
//! 1. The residual `F` and the Jacobian `J` (forward differences with step
//!    `sqrt(epsilon) * max(|x_j|, scale_j)`, or the step of the caller, or the Jacobian of the
//!    caller). The unknowns are scaled: the trust region measures `|x_j / scale_j|`.
//! 2. The Newton step `pN` solves `J pN = -F` by Householder QR with column pivoting. The
//!    gradient is `g = J^T F` and the Cauchy step is `pC = -(|g|^2 / |J g|^2) g`. With trust
//!    radius `d`: take `pN` when `|pN| <= d`; otherwise `-(d / |g|) g` when `|pC| >= d`;
//!    otherwise `pC + t (pN - pC)` with the `t` in `[0, 1]` that gives the length `d`. For a
//!    singular `J` only the Cauchy step is used.
//! 3. Ratio `r = (|F|^2 - |F_new|^2) / (|F|^2 - |F + J p|^2)`. A step is accepted for
//!    `r > 1e-4`. For `r < 0.25`: `d = |p| / 4`. For `r > 0.75` and `|p|` near `d`: `d = 2 d`.
//! 4. Broyden update `J = J + ((F_new - F - J p) p^T) / (p^T p)`. `J` is computed new after two
//!    rejected steps in a row or after `n` updates.
//! 5. Success when `max|F_i| <= f_tol` ([`SystemStop::Residual`]), or when the step is at or
//!    below `x_tol` relative to `x` and `max|F_i|` is small ([`SystemStop::Step`]). A small step
//!    with a large residual, or a vanishing trust radius, ends with [`SystemStop::NoProgress`]:
//!    the point may be a local minimum of `|F|` and no root. [`SystemStop::EvaluationLimit`]
//!    ends a run that used its calls.
//!
//! Units: `x` and `x_tol` have the unit of the unknowns; `F` and `f_tol` have the unit of the
//! equations. Convergence is superlinear near a regular root and slow (linear) near a root where
//! `J` is singular, for example the Powell singular function.
//!
//! The function `f(x, out)` fills the residual slice `out` and returns `false` when the point `x`
//! is not allowed (a step to it is refused and the trust radius shrinks). A NaN or infinite
//! residual at the start point or in a difference step is an error; at a trial step it refuses
//! the step. Uncertainty versions (`_u`, `_propagate`) do not exist: no function of this crate has
//! them, and a first-order rule for a root `x = x(p)` needs `dF/dp`, which the caller supplies
//! with [`crate::implicit::attach_derivative`] for one unknown. The `_f32` versions are the same
//! functions with `T = f32`.
//!
//! Citations: Powell's hybrid method (dogleg with rank one updates; `read: via` the task
//! `ROOTS-SYSTEMS-OF-EQUATIONS-RS`, locator `missing`); Householder QR with column pivoting and
//! Broyden's update (classical, `read: none`).
//!
//! ```
//! use ricemath_roots::system::{solve_system, work_len, SystemOptions, SystemStop};
//! // x^2 + y^2 = 4 and x y = 1, from (2, 0.5).
//! let mut x = [2.0_f64, 0.5];
//! let mut work = [0.0_f64; 2 * 4 + 22];
//! assert_eq!(work.len(), work_len(2));
//! let r = solve_system(
//!     |x: &[f64], out: &mut [f64]| {
//!         out[0] = x[0] * x[0] + x[1] * x[1] - 4.0;
//!         out[1] = x[0] * x[1] - 1.0;
//!         true
//!     },
//!     &mut x,
//!     &SystemOptions::default(),
//!     &mut work,
//! )
//! .unwrap();
//! assert_eq!(r.stop, SystemStop::Residual);
//! assert!((x[0] * x[1] - 1.0).abs() < 1e-9);
//! ```

use crate::float::Float;
use crate::outcome::Error;

/// The largest number of unknowns.
pub const MAX_UNKNOWNS: usize = 50;

/// The length of the work slice for `n` unknowns: `2 n^2 + 11 n` elements.
///
/// # Usage
///
/// Allocate a slice of this length and pass it as `work` to [`solve_system`].
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_roots::system::work_len(2), 30);
/// ```
///
/// # See also
///
/// [`solve_system`], [`solve_system_with_jacobian`].
///
/// # References
///
/// ```text
/// - No outside source: definition (the definition is in the method page).
/// - Method: docs/methods/system.md#work_len
/// ```
#[must_use]
pub const fn work_len(n: usize) -> usize {
    2 * n * n + 11 * n
}

/// Why a run ended without an error. See the module documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SystemStop {
    /// `max|F_i| <= f_tol`.
    Residual,
    /// The step is at or below `x_tol` relative to `x`, and `max|F_i|` is small.
    Step,
    /// No progress: the point may be a local minimum of `|F|` and no root.
    NoProgress,
    /// The limit of calls of `f` was reached.
    EvaluationLimit,
}

/// Settings of the system solvers. Change a field after [`SystemOptions::default`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SystemOptions<'a, T> {
    /// Stop when `max|F_i| <= f_tol` (unit of the equations). Finite, at least 0.
    pub f_tol: T,
    /// Stop when the scaled step is at or below `x_tol` times `max(|x/scale|, 1)`. Finite, at
    /// least 0.
    pub x_tol: T,
    /// The limit of calls of `f` (each call counts one, also the calls of a difference
    /// Jacobian). At least 1.
    pub max_evals: u32,
    /// The scale of each unknown (unit of the unknown), `n` finite values above 0. Default
    /// (`None`): `|x_j|` of the start, or 1 for 0.
    pub scale: Option<&'a [T]>,
    /// The difference step of each unknown (unit of the unknown), `n` finite values above 0.
    /// Default (`None`): `sqrt(epsilon) * max(|x_j|, scale_j)`. Not used with a given Jacobian.
    pub step: Option<&'a [T]>,
}

impl<T: Float> Default for SystemOptions<'_, T> {
    fn default() -> Self {
        Self {
            f_tol: T::from_f64(1e-10).max(T::from_u32(32) * T::EPSILON),
            x_tol: T::from_u32(8) * T::EPSILON,
            max_evals: 10_000,
            scale: None,
            step: None,
        }
    }
}

/// The result of a run. The root is in `x()` and in the slice the caller gave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemRoot<T> {
    /// Why the run ended.
    pub stop: SystemStop,
    /// The largest `|F_i|` at the result (unit of the equations).
    pub residual: T,
    /// The number of accepted and rejected steps.
    pub iterations: u32,
    /// The number of calls of `f`, difference Jacobian calls included.
    pub evaluations: u32,
    /// The number of calls of the Jacobian of the caller (0 for [`solve_system`]).
    pub jacobian_evaluations: u32,
    /// The estimate of the condition of the scaled `J`: the ratio of the largest to the smallest
    /// diagonal entry of `R` in the QR with pivoting; infinite for a singular `J`.
    pub condition: T,
    n: usize,
    x: [T; MAX_UNKNOWNS],
    f: [T; MAX_UNKNOWNS],
}

impl<T: Float> SystemRoot<T> {
    /// The root estimate, `n` values (unit of the unknowns).
    ///
    /// # Usage
    ///
    /// Read after a solver call returns.
    ///
    /// # Examples
    ///
    /// See [`solve_system`].
    ///
    /// # See also
    ///
    /// [`SystemRoot::f`].
    ///
    /// # References
    ///
    /// ```text
    /// - No outside source: definition (the definition is in the method page).
    /// - Method: docs/methods/system.md#systemrootx
    /// ```
    #[must_use]
    pub fn x(&self) -> &[T] {
        self.x.get(..self.n).unwrap_or(&[])
    }
    /// The residual `F(x)` at the root estimate, `n` values (unit of the equations).
    ///
    /// # Usage
    ///
    /// Read after a solver call returns.
    ///
    /// # Examples
    ///
    /// See [`solve_system`].
    ///
    /// # See also
    ///
    /// [`SystemRoot::x`].
    ///
    /// # References
    ///
    /// ```text
    /// - No outside source: definition (the definition is in the method page).
    /// - Method: docs/methods/system.md#systemrootf
    /// ```
    #[must_use]
    pub fn f(&self) -> &[T] {
        self.f.get(..self.n).unwrap_or(&[])
    }
}

fn at<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}

fn put<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(e) = s.get_mut(i) {
        *e = v;
    }
}

fn dot<T: Float>(a: &[T], b: &[T]) -> T {
    a.iter().zip(b).fold(T::ZERO, |s, (&p, &q)| s + p * q)
}

fn max_abs<T: Float>(a: &[T]) -> T {
    a.iter()
        .fold(T::ZERO, |m, &v| if v.abs() > m { v.abs() } else { m })
}

/// Slices of the work memory.
struct Ws<'a, T> {
    fv: &'a mut [T],
    fnw: &'a mut [T],
    xn: &'a mut [T],
    p: &'a mut [T],
    pn: &'a mut [T],
    g: &'a mut [T],
    t: &'a mut [T],
    jp: &'a mut [T],
    beta: &'a mut [T],
    rd: &'a mut [T],
    sc: &'a mut [T],
    jac: &'a mut [T],
    qr: &'a mut [T],
}

fn carve<T>(work: &mut [T], n: usize) -> Ws<'_, T> {
    let (fv, r) = work.split_at_mut(n);
    let (fnw, r) = r.split_at_mut(n);
    let (xn, r) = r.split_at_mut(n);
    let (p, r) = r.split_at_mut(n);
    let (pn, r) = r.split_at_mut(n);
    let (g, r) = r.split_at_mut(n);
    let (t, r) = r.split_at_mut(n);
    let (jp, r) = r.split_at_mut(n);
    let (beta, r) = r.split_at_mut(n);
    let (rd, r) = r.split_at_mut(n);
    let (sc, r) = r.split_at_mut(n);
    let (jac, r) = r.split_at_mut(n * n);
    let (qr, _) = r.split_at_mut(n * n);
    Ws {
        fv,
        fnw,
        xn,
        p,
        pn,
        g,
        t,
        jp,
        beta,
        rd,
        sc,
        jac,
        qr,
    }
}

enum Eval<T> {
    Good,
    Refused,
    NonFinite(T, T),
}

fn call<T: Float, F: FnMut(&[T], &mut [T]) -> bool>(
    f: &mut F,
    x: &[T],
    out: &mut [T],
    evals: &mut u32,
) -> Eval<T> {
    *evals += 1;
    if !f(x, out) {
        return Eval::Refused;
    }
    for (i, &v) in out.iter().enumerate() {
        if !v.is_finite() {
            return Eval::NonFinite(at(x, i), v);
        }
    }
    Eval::Good
}

fn invalid<T>(reason: &'static str) -> Error<T> {
    Error::InvalidInput { reason }
}

fn validate<T: Float>(x: &[T], o: &SystemOptions<'_, T>, work: &[T]) -> Result<(), Error<T>> {
    let n = x.len();
    if n == 0 || n > MAX_UNKNOWNS {
        return Err(invalid("the number of unknowns must be 1 to 50"));
    }
    if work.len() < work_len(n) {
        return Err(invalid("work is shorter than work_len(n)"));
    }
    if x.iter().any(|v| !v.is_finite()) {
        return Err(invalid("the start point is not finite"));
    }
    let tol_ok = |v: T| v.is_finite() && v >= T::ZERO;
    if !tol_ok(o.f_tol) || !tol_ok(o.x_tol) {
        return Err(invalid("f_tol and x_tol must be finite and at least 0"));
    }
    if o.max_evals == 0 {
        return Err(invalid("max_evals must be at least 1"));
    }
    for (s, reason) in [
        (o.scale, "scale needs n finite values above 0"),
        (o.step, "step needs n finite values above 0"),
    ] {
        if let Some(s) = s
            && (s.len() != n || s.iter().any(|&v| !v.is_finite() || v <= T::ZERO))
        {
            return Err(invalid(reason));
        }
    }
    Ok(())
}

/// Householder QR with column pivoting of `ws.qr` (a copy of `J`). Returns the permutation and
/// the condition estimate (infinite when singular).
fn factor<T: Float>(ws: &mut Ws<'_, T>, n: usize, perm: &mut [u8; MAX_UNKNOWNS]) -> (bool, T) {
    ws.qr.copy_from_slice(ws.jac);
    for (k, p) in perm.iter_mut().take(n).enumerate() {
        *p = u8::try_from(k).unwrap_or(0);
    }
    for k in 0..n {
        let mut best = k;
        let mut best_sq = -T::ONE;
        for j in k..n {
            let s = (k..n).fold(T::ZERO, |s, i| {
                s + at(ws.qr, i * n + j) * at(ws.qr, i * n + j)
            });
            if s > best_sq {
                best_sq = s;
                best = j;
            }
        }
        if best != k {
            for i in 0..n {
                ws.qr.swap(i * n + k, i * n + best);
            }
            perm.swap(k, best);
        }
        let norm = best_sq.sqrt();
        if norm.is_nan() || norm <= T::ZERO {
            put(ws.rd, k, T::ZERO);
            put(ws.beta, k, T::ZERO);
            continue;
        }
        let x0 = at(ws.qr, k * n + k);
        let alpha = if x0 > T::ZERO { -norm } else { norm };
        put(ws.qr, k * n + k, x0 - alpha);
        put(ws.rd, k, alpha);
        put(ws.beta, k, T::ONE / (norm * (norm + x0.abs())));
        for j in k + 1..n {
            let s = (k..n).fold(T::ZERO, |s, i| {
                s + at(ws.qr, i * n + k) * at(ws.qr, i * n + j)
            });
            let s = s * at(ws.beta, k);
            for i in k..n {
                let v = at(ws.qr, i * n + j) - s * at(ws.qr, i * n + k);
                put(ws.qr, i * n + j, v);
            }
        }
    }
    let big = at(ws.rd, 0).abs();
    let small = at(ws.rd, n - 1).abs();
    let singular = small.is_nan() || small <= T::from_usize(n) * T::EPSILON * big;
    let cond = if singular { T::INFINITY } else { big / small };
    (singular, cond)
}

/// Solves `J pn = -F` with the factors of [`factor`].
fn newton_step<T: Float>(ws: &mut Ws<'_, T>, n: usize, perm: &[u8; MAX_UNKNOWNS]) {
    for i in 0..n {
        put(ws.t, i, -at(ws.fv, i));
    }
    for k in 0..n {
        let s = (k..n).fold(T::ZERO, |s, i| s + at(ws.qr, i * n + k) * at(ws.t, i));
        let s = s * at(ws.beta, k);
        for i in k..n {
            let v = at(ws.t, i) - s * at(ws.qr, i * n + k);
            put(ws.t, i, v);
        }
    }
    for k in (0..n).rev() {
        let s = (k + 1..n).fold(at(ws.t, k), |s, j| s - at(ws.qr, k * n + j) * at(ws.t, j));
        put(ws.t, k, s / at(ws.rd, k));
    }
    for k in 0..n {
        let col = usize::from(perm.get(k).copied().unwrap_or(0));
        put(ws.pn, col, at(ws.t, k));
    }
}

/// Fills `ws.p` with the dogleg step of trust radius `d`. `gg = |g|^2`, `tt = |J g|^2`.
fn dogleg<T: Float>(ws: &mut Ws<'_, T>, newton: bool, d: T, gg: T, tt: T) {
    let pnn = dot(ws.pn, ws.pn).sqrt();
    if newton && pnn <= d {
        ws.p.copy_from_slice(ws.pn);
        return;
    }
    let gnorm = gg.sqrt();
    let alpha = gg / tt;
    let cauchy_len = alpha * gnorm;
    if !(cauchy_len.is_finite()) || cauchy_len >= d {
        let c = d / gnorm;
        for (p, &g) in ws.p.iter_mut().zip(ws.g.iter()) {
            *p = -c * g;
        }
        return;
    }
    // The Cauchy point is inside the region.
    for (p, &g) in ws.p.iter_mut().zip(ws.g.iter()) {
        *p = -alpha * g;
    }
    if !newton {
        return;
    }
    // t in [0, 1] with |pC + t (pN - pC)| = d.
    for (u, (&a, &b)) in ws.t.iter_mut().zip(ws.pn.iter().zip(ws.p.iter())) {
        *u = a - b;
    }
    let a = dot(ws.t, ws.t);
    let b = dot(ws.p, ws.t);
    let c = dot(ws.p, ws.p) - d * d;
    let disc = (b * b - a * c).max(T::ZERO).sqrt();
    let t = if b > T::ZERO {
        -c / (b + disc)
    } else {
        (disc - b) / a
    };
    let t = t.max(T::ZERO).min(T::ONE);
    for (p, &u) in ws.p.iter_mut().zip(ws.t.iter()) {
        *p += t * u;
    }
}

/// Solves `F(x) = 0` for `n = x.len()` unknowns with a forward difference Jacobian.
///
/// `x` is the start point and receives the result. `work` has at least [`work_len`]`(n)`
/// elements.
///
/// # Usage
///
/// Use this for `n` equations in `n` unknowns, `1 <= n <= 50`, when no Jacobian is at hand.
/// `f` fills the residual and returns `false` for a point that is not allowed.
///
/// # See also
///
/// [`solve_system_with_jacobian`] takes an analytic Jacobian.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n` outside `1..=50`, a short `work`, a non-finite start point, a
/// bad option, a start point that `f` refuses, or a difference step that `f` refuses in both
/// directions; [`Error::NonFiniteValue`] for a NaN or infinite residual at the start point or in
/// a difference step.
///
/// # Examples
///
/// ```
/// use ricemath_roots::system::{solve_system, SystemOptions};
/// let mut x = [0.0_f64, 0.0];
/// let mut work = [0.0_f64; 2 * 4 + 22];
/// // x + y = 3 and x - y = 1.
/// let r = solve_system(
///     |x: &[f64], out: &mut [f64]| {
///         out[0] = x[0] + x[1] - 3.0;
///         out[1] = x[0] - x[1] - 1.0;
///         true
///     },
///     &mut x,
///     &SystemOptions::default(),
///     &mut work,
/// )
/// .unwrap();
/// assert!((r.x()[0] - 2.0).abs() < 1e-9 && (r.x()[1] - 1.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// ```text
/// - ricemath-roots project (2026), Plan and task texts of the project (domains/num-numerics-core.md and the seed brief) (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); algorithm)
/// - Method: docs/methods/system.md#solve_system
/// - Gap: Powell's hybrid method and Householder QR were not read; the method text of the task is the only source
/// - Note: Powell's hybrid method (dogleg with Broyden rank one updates) is taken from the method text of the task ROOTS-SYSTEMS-OF-EQUATIONS-RS; no paper and no source code was read. Householder QR with column pivoting is classical and was not read. No work entry exists for them because no publication data were checked.
/// ```
pub fn solve_system<T, F>(
    mut f: F,
    x: &mut [T],
    options: &SystemOptions<'_, T>,
    work: &mut [T],
) -> Result<SystemRoot<T>, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &mut [T]) -> bool,
{
    solve(&mut f, None::<&mut NoJac<T>>, x, options, work)
}

/// Solves `F(x) = 0` with the Jacobian of the caller.
///
/// `jac(x, out)` fills the row-major `n * n` slice `out` with `out[i * n + j] = dF_i/dx_j` and
/// returns `false` when `x` is not allowed. Otherwise like [`solve_system`]; the Jacobian counts
/// in `jacobian_evaluations`, not in `evaluations`.
///
/// # Usage
///
/// Use this when the Jacobian is known in closed form; `jac` fills it row by row.
///
/// # See also
///
/// [`solve_system`] uses forward differences.
///
/// # Errors
///
/// The errors of [`solve_system`], and [`Error::InvalidInput`] for a Jacobian that the caller
/// refuses or that has a non-finite entry.
///
/// # Examples
///
/// ```
/// use ricemath_roots::system::{solve_system_with_jacobian, SystemOptions};
/// let mut x = [2.0_f64, 0.5];
/// let mut work = [0.0_f64; 2 * 4 + 22];
/// // x^2 + y^2 = 4 and x y = 1.
/// let r = solve_system_with_jacobian(
///     |x: &[f64], out: &mut [f64]| {
///         out[0] = x[0] * x[0] + x[1] * x[1] - 4.0;
///         out[1] = x[0] * x[1] - 1.0;
///         true
///     },
///     |x: &[f64], out: &mut [f64]| {
///         out.copy_from_slice(&[2.0 * x[0], 2.0 * x[1], x[1], x[0]]);
///         true
///     },
///     &mut x,
///     &SystemOptions::default(),
///     &mut work,
/// )
/// .unwrap();
/// assert!(r.residual < 1e-10);
/// ```
///
/// # References
///
/// Same method as [`crate::system::solve_system()`]; see its sources.
///
/// ```text
/// - Gap: same method as solve_system, which has no read source
/// - Note: The same routine with the Jacobian of the caller instead of forward differences.
/// ```
pub fn solve_system_with_jacobian<T, F, G>(
    mut f: F,
    mut jac: G,
    x: &mut [T],
    options: &SystemOptions<'_, T>,
    work: &mut [T],
) -> Result<SystemRoot<T>, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &mut [T]) -> bool,
    G: FnMut(&[T], &mut [T]) -> bool,
{
    solve(&mut f, Some(&mut jac), x, options, work)
}

type NoJac<T> = fn(&[T], &mut [T]) -> bool;

fn fd_jacobian<T: Float, F: FnMut(&[T], &mut [T]) -> bool>(
    f: &mut F,
    x: &mut [T],
    ws: &mut Ws<'_, T>,
    steps: Option<&[T]>,
    evals: &mut u32,
) -> Result<(), Error<T>> {
    let n = x.len();
    let root_eps = T::EPSILON.sqrt();
    for j in 0..n {
        let xj = at(x, j);
        let h = match steps {
            Some(s) => at(s, j),
            None => root_eps * xj.abs().max(at(ws.sc, j)),
        };
        let mut done = false;
        for h in [h, -h] {
            let xs = xj + h;
            let h = xs - xj;
            put(x, j, xs);
            let r = call(f, x, ws.fnw, evals);
            put(x, j, xj);
            match r {
                Eval::Good => {
                    for i in 0..n {
                        let v = (at(ws.fnw, i) - at(ws.fv, i)) / h * at(ws.sc, j);
                        put(ws.jac, i * n + j, v);
                    }
                    done = true;
                    break;
                }
                Eval::Refused => {}
                Eval::NonFinite(x, value) => return Err(Error::NonFiniteValue { x, value }),
            }
        }
        if !done {
            return Err(invalid("a difference step leaves the allowed region"));
        }
    }
    Ok(())
}

fn scaled_norm<T: Float>(x: &[T], sc: &[T]) -> T {
    x.iter()
        .zip(sc)
        .fold(T::ZERO, |s, (&a, &b)| s + (a / b) * (a / b))
        .sqrt()
}

/// Counters of a run.
struct Counts {
    evals: u32,
    jevals: u32,
    iters: u32,
}

/// Computes `J` at `x`. Returns `Ok(false)` when the call limit stops the run.
fn refresh_jacobian<T, F, G>(
    f: &mut F,
    jac: &mut Option<&mut G>,
    x: &mut [T],
    ws: &mut Ws<'_, T>,
    o: &SystemOptions<'_, T>,
    c: &mut Counts,
) -> Result<bool, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &mut [T]) -> bool,
    G: FnMut(&[T], &mut [T]) -> bool,
{
    let n = x.len();
    if let Some(g) = jac.as_mut() {
        c.jevals += 1;
        if !g(x, ws.jac) {
            return Err(invalid("the Jacobian refuses the point"));
        }
        if ws.jac.iter().any(|v| !v.is_finite()) {
            return Err(invalid("the Jacobian has a non-finite entry"));
        }
        for (k, v) in ws.jac.iter_mut().enumerate() {
            *v *= at(ws.sc, k % n);
        }
        return Ok(true);
    }
    let needed = u32::try_from(n).unwrap_or(u32::MAX);
    if c.evals.saturating_add(needed) > o.max_evals {
        return Ok(false);
    }
    fd_jacobian(f, x, ws, o.step, &mut c.evals)?;
    Ok(true)
}

/// Factors `J`, computes the Newton step, `g = J^T F` and `t = J g`.
/// Returns `(singular, condition, |g|^2, |J g|^2)`.
fn direction<T: Float>(
    ws: &mut Ws<'_, T>,
    n: usize,
    perm: &mut [u8; MAX_UNKNOWNS],
) -> (bool, T, T, T) {
    let (singular, cond) = factor(ws, n, perm);
    if !singular {
        newton_step(ws, n, perm);
    }
    for j in 0..n {
        let s = (0..n).fold(T::ZERO, |s, i| s + at(ws.jac, i * n + j) * at(ws.fv, i));
        put(ws.g, j, s);
    }
    for i in 0..n {
        let s = (0..n).fold(T::ZERO, |s, j| s + at(ws.jac, i * n + j) * at(ws.g, j));
        put(ws.jp, i, s);
    }
    (singular, cond, dot(ws.g, ws.g), dot(ws.jp, ws.jp))
}

/// Calls `f` at `x + scale * p`; leaves `J p` in `ws.t` and returns the ratio of the actual to the
/// predicted reduction of `|F|^2` (negative when the step is refused).
fn trial<T: Float, F: FnMut(&[T], &mut [T]) -> bool>(
    f: &mut F,
    x: &[T],
    ws: &mut Ws<'_, T>,
    fnorm2: T,
    c: &mut Counts,
) -> T {
    let n = x.len();
    for j in 0..n {
        put(ws.xn, j, at(x, j) + at(ws.sc, j) * at(ws.p, j));
    }
    c.iters += 1;
    let ok = matches!(call(f, ws.xn, ws.fnw, &mut c.evals), Eval::Good);
    for i in 0..n {
        let s = (0..n).fold(T::ZERO, |s, j| s + at(ws.jac, i * n + j) * at(ws.p, j));
        put(ws.t, i, s);
    }
    if !ok {
        return -T::ONE;
    }
    let pred_norm2 = ws
        .fv
        .iter()
        .zip(ws.t.iter())
        .fold(T::ZERO, |s, (&a, &b)| s + (a + b) * (a + b));
    let pred = fnorm2 - pred_norm2;
    let actual = fnorm2 - dot(ws.fnw, ws.fnw);
    if pred > T::ZERO {
        actual / pred
    } else if actual > T::ZERO {
        T::ONE
    } else {
        -T::ONE
    }
}

/// Broyden update with the old `J` (and `J p` in `ws.t`), then the new point.
fn accept<T: Float>(x: &mut [T], ws: &mut Ws<'_, T>) {
    let n = x.len();
    let pp = dot(ws.p, ws.p);
    if pp > T::ZERO {
        for i in 0..n {
            let r = (at(ws.fnw, i) - at(ws.fv, i) - at(ws.t, i)) / pp;
            for j in 0..n {
                let v = at(ws.jac, i * n + j) + r * at(ws.p, j);
                put(ws.jac, i * n + j, v);
            }
        }
    }
    x.copy_from_slice(ws.xn);
    ws.fv.copy_from_slice(ws.fnw);
}

/// The trust radius rule of the ratio `r` for a step of length `pnorm`.
fn update_radius<T: Float>(d: T, ratio: T, pnorm: T) -> T {
    if ratio < T::from_f64(0.25) {
        pnorm * T::from_f64(0.25)
    } else if ratio > T::from_f64(0.75) && pnorm >= T::from_f64(0.8) * d {
        T::TWO * d
    } else {
        d
    }
}

fn solve<T, F, G>(
    f: &mut F,
    mut jac: Option<&mut G>,
    x: &mut [T],
    o: &SystemOptions<'_, T>,
    work: &mut [T],
) -> Result<SystemRoot<T>, Error<T>>
where
    T: Float,
    F: FnMut(&[T], &mut [T]) -> bool,
    G: FnMut(&[T], &mut [T]) -> bool,
{
    validate(x, o, work)?;
    let n = x.len();
    let mut ws = carve(work, n);
    let mut c = Counts {
        evals: 0,
        jevals: 0,
        iters: 0,
    };
    start(f, x, o, &mut ws, &mut c)?;
    let mut fnorm2 = dot(ws.fv, ws.fv);
    let mut d = T::from_u32(100) * scaled_norm(x, ws.sc).max(T::ONE);
    let small_f = o.f_tol.max(T::EPSILON).sqrt();
    let mut perm = [0_u8; MAX_UNKNOWNS];
    let (mut need_jac, mut rejects, mut updates) = (true, 0_u32, 0_usize);
    let mut cond = T::INFINITY;
    let stop = 'outer: loop {
        if max_abs(ws.fv) <= o.f_tol {
            break SystemStop::Residual;
        }
        if need_jac {
            if !refresh_jacobian(f, &mut jac, x, &mut ws, o, &mut c)? {
                break SystemStop::EvaluationLimit;
            }
            (updates, rejects) = (0, 0);
        }
        let (singular, cn, gg, tt) = direction(&mut ws, n, &mut perm);
        cond = cn;
        if gg.is_nan() || gg <= T::ZERO {
            break SystemStop::NoProgress;
        }
        loop {
            dogleg(&mut ws, !singular, d, gg, tt);
            let pnorm = dot(ws.p, ws.p).sqrt();
            if c.evals >= o.max_evals {
                break 'outer SystemStop::EvaluationLimit;
            }
            let ratio = trial(f, x, &mut ws, fnorm2, &mut c);
            d = update_radius(d, ratio, pnorm);
            let tiny = o.x_tol * scaled_norm(x, ws.sc).max(T::ONE);
            if ratio > T::from_f64(1e-4) {
                accept(x, &mut ws);
                fnorm2 = dot(ws.fv, ws.fv);
                updates += 1;
                rejects = 0;
                let fmax = max_abs(ws.fv);
                if fmax <= o.f_tol {
                    break 'outer SystemStop::Residual;
                }
                if pnorm <= o.x_tol * scaled_norm(x, ws.sc).max(T::ONE) {
                    let small = fmax <= small_f;
                    break 'outer if small {
                        SystemStop::Step
                    } else {
                        SystemStop::NoProgress
                    };
                }
                need_jac = updates >= n;
                break;
            }
            rejects += 1;
            if d <= tiny {
                let small = max_abs(ws.fv) <= small_f;
                break 'outer if small {
                    SystemStop::Step
                } else {
                    SystemStop::NoProgress
                };
            }
            if rejects >= 2 && updates > 0 {
                need_jac = true;
                break;
            }
        }
    };
    Ok(finish(stop, x, &ws, &c, cond))
}

fn finish<T: Float>(
    stop: SystemStop,
    x: &[T],
    ws: &Ws<'_, T>,
    c: &Counts,
    cond: T,
) -> SystemRoot<T> {
    let mut res = SystemRoot {
        stop,
        residual: max_abs(ws.fv),
        iterations: c.iters,
        evaluations: c.evals,
        jacobian_evaluations: c.jevals,
        condition: cond,
        n: x.len(),
        x: [T::ZERO; MAX_UNKNOWNS],
        f: [T::ZERO; MAX_UNKNOWNS],
    };
    for (dst, &src) in res.x.iter_mut().zip(x.iter()) {
        *dst = src;
    }
    for (dst, &src) in res.f.iter_mut().zip(ws.fv.iter()) {
        *dst = src;
    }
    res
}

/// Sets the scales and calls `f` at the start point.
fn start<T: Float, F: FnMut(&[T], &mut [T]) -> bool>(
    f: &mut F,
    x: &[T],
    o: &SystemOptions<'_, T>,
    ws: &mut Ws<'_, T>,
    c: &mut Counts,
) -> Result<(), Error<T>> {
    for j in 0..x.len() {
        let s = match o.scale {
            Some(s) => at(s, j),
            None if at(x, j) == T::ZERO => T::ONE,
            None => at(x, j).abs(),
        };
        put(ws.sc, j, s);
    }
    match call(f, x, ws.fv, &mut c.evals) {
        Eval::Good => Ok(()),
        Eval::Refused => Err(invalid("the start point is not allowed")),
        Eval::NonFinite(x, value) => Err(Error::NonFiniteValue { x, value }),
    }
}
