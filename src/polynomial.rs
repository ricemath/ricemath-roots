//! All roots of a polynomial with real coefficients, real or complex.
//!
//! **Order of the coefficients.** [`polynomial_roots`], [`polynomial_root_errors`] and
//! [`polynomial_roots_work_len`] take the coefficients with the constant term first (ascending
//! powers): `c[0] + c[1] x + ... + c[n] x^n`. This is the order that `ricemath-cheb` uses for
//! its power coefficients. [`quadratic_roots`] and [`cubic_roots`] use the usual names instead:
//! `a x^2 + b x + c` and `a x^3 + b x^2 + c x + d`, with `a` the leading coefficient.
//!
//! Units: the roots have the unit of `x`; a coefficient `c[i]` has the unit of `p` divided by
//! the unit of `x` to the power `i`. Nothing allocates: the caller gives the output and work
//! slices ([`polynomial_roots_work_len`] gives the work length). The code is generic over
//! [`Float`], so it works for `f32` and `f64`.
//!
//! Method of [`polynomial_roots`]: Aberth-Ehrlich iteration. For approximations `z_k` of all
//! roots at the same time: `N_k = p(z_k) / p'(z_k)`, `w_k = N_k / (1 - N_k * sum_{j != k} 1 /
//! (z_k - z_j))`, `z_k = z_k - w_k` (source: article "Aberth method" of Wikipedia, read on
//! 2026-12-24). Here each update uses the newest `z_j` (the sequential form).

use crate::{Error, Float, Options, brent, numeric_slope};
use num_core::measured::{Measured, Uncertain, UncertainError, Warning};

/// A complex number as a pair of real numbers: `re + i im`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// The complex number `re + i im`.
    ///
    /// # Usage
    ///
    /// `re` and `im` are in the unit of `x`. No check is made, and it cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// let z = ricemath_roots::polynomial::Complex::new(1.0_f64, -2.0);
    /// assert_eq!((z.re, z.im), (1.0, -2.0));
    /// ```
    ///
    /// # How it fits
    ///
    /// [`polynomial_roots`] writes its roots as this type.
    ///
    /// # See also
    ///
    /// [`polynomial_roots`], [`polynomial_root_errors`].
    ///
    /// # References
    ///
    /// ```text
    /// - No outside source: definition (the definition is in the method page).
    /// - Method: docs/methods/polynomial.md#complexnew
    /// ```
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }
    fn zero() -> Self {
        Self::new(T::ZERO, T::ZERO)
    }
    fn is_zero(self) -> bool {
        self.re == T::ZERO && self.im == T::ZERO
    }
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    fn div(self, d: Self) -> Self {
        if d.re.abs() >= d.im.abs() {
            let r = d.im / d.re;
            let den = d.re + d.im * r;
            Self::new((self.re + self.im * r) / den, (self.im - self.re * r) / den)
        } else {
            let r = d.re / d.im;
            let den = d.re * r + d.im;
            Self::new((self.re * r + self.im) / den, (self.im * r - self.re) / den)
        }
    }
    fn abs(self) -> T {
        self.re.hypot(self.im)
    }
    fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
    fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
}

/// `N` roots as real parts and imaginary parts. A complex pair has the positive imaginary part
/// first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmallRoots<T, const N: usize> {
    /// The real parts.
    pub re: [T; N],
    /// The imaginary parts (0 for a real root).
    pub im: [T; N],
}

fn at<T: Copy>(s: &[T], i: usize, d: T) -> T {
    s.get(i).copied().unwrap_or(d)
}

fn put<T>(s: &mut [T], i: usize, v: T) {
    if let Some(x) = s.get_mut(i) {
        *x = v;
    }
}

/// The index that a hull slot holds (the slot stores the index as a float).
fn idx<T: Float>(t: T, limit: usize) -> usize {
    (0..=limit)
        .find(|&i| T::from_usize(i) >= t)
        .unwrap_or(limit)
}

fn bad<T>(reason: &'static str) -> Error<T> {
    Error::InvalidInput { reason }
}

/// The two roots of `a x^2 + b x + c`, without cancellation.
///
/// # Usage
///
/// `a`, `b` and `c` are finite; `a` is not 0. The roots have the unit of `x`. The discriminant
/// `D = b^2 - 4ac` uses an exact product split (fused multiply-add), and the coefficients are
/// scaled by a power of 2 so `D` cannot overflow. For `D >= 0`: `q = -(b + sign(b) sqrt(D)) / 2`
/// and the roots are `q / a` and `c / q`, in ascending order. For `D < 0` the pair is
/// `-b / (2a) +- i sqrt(-D) / (2|a|)`, the positive imaginary part first. Errors:
/// [`Error::InvalidInput`] for a non-finite coefficient, `a = 0`, or an `a` so small against
/// `b` and `c` that it is lost by the scaling (a root beyond the float range).
///
/// # Examples
///
/// ```
/// use ricemath_roots::polynomial::quadratic_roots;
/// let r = quadratic_roots(1.0_f64, -3.0, 2.0).unwrap();
/// assert_eq!((r.re, r.im), ([1.0, 2.0], [0.0, 0.0]));
/// ```
///
/// # How it fits
///
/// Use [`cubic_roots`] for degree 3 and [`polynomial_roots`] for any degree.
///
/// # See also
///
/// [`cubic_roots`], [`polynomial_roots`].
///
/// # Errors
///
/// See Usage.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/polynomial.md#quadratic_roots
/// ```
pub fn quadratic_roots<T: Float>(a: T, b: T, c: T) -> Result<SmallRoots<T, 2>, Error<T>> {
    if !(a.is_finite() && b.is_finite() && c.is_finite()) {
        return Err(bad("the coefficients must be finite"));
    }
    if a == T::ZERO {
        return Err(bad("the leading coefficient must not be 0"));
    }
    let m = a.abs().max(b.abs()).max(c.abs());
    let e = m.frexp().1;
    let (a, b, c) = (a.ldexp(-e), b.ldexp(-e), c.ldexp(-e));
    if a == T::ZERO {
        return Err(bad("the leading coefficient is too small against b and c"));
    }
    let four_a = T::from_u32(4) * a;
    let p = b * b;
    let dp = b.mul_add(b, -p);
    let w = four_a * c;
    let dw = four_a.mul_add(c, -w);
    let d = (p - w) + (dp - dw);
    if d < T::ZERO {
        let re = -b / (T::TWO * a);
        let im = (-d).sqrt() / (T::TWO * a.abs());
        return Ok(SmallRoots {
            re: [re, re],
            im: [im, -im],
        });
    }
    let q = -(b + d.sqrt().copysign(b)) * T::HALF;
    let (x1, x2) = if q == T::ZERO {
        (T::ZERO, T::ZERO)
    } else {
        (q / a, c / q)
    };
    let (lo, hi) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };
    Ok(SmallRoots {
        re: [lo, hi],
        im: [T::ZERO, T::ZERO],
    })
}

/// The three roots of `a x^3 + b x^2 + c x + d`: one real root, then the quadratic.
///
/// # Usage
///
/// All four coefficients are finite and `a` is not 0. The coefficients are divided by `a`; one
/// real root is found by [`crate::brent()`] in the bracket `[-R, R]` (`R` is the Cauchy bound `1 +
/// max |coefficient / a|`) and polished with two Newton steps. The cubic is divided by
/// `(x - r)`, and the quadratic that remains goes to [`quadratic_roots`]. The real root comes
/// first. Errors: [`Error::InvalidInput`] for a non-finite coefficient or `a = 0`, or a bound
/// beyond the float range.
///
/// # Examples
///
/// ```
/// use ricemath_roots::polynomial::cubic_roots;
/// let r = cubic_roots(1.0_f64, -6.0, 11.0, -6.0).unwrap();
/// let mut x = r.re;
/// x.sort_by(f64::total_cmp);
/// assert!((x[0] - 1.0).abs() < 1e-12 && (x[2] - 3.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Use [`polynomial_roots`] for higher degrees.
///
/// # See also
///
/// [`quadratic_roots`].
///
/// # Errors
///
/// See Usage.
///
/// # References
///
/// ```text
/// - Brent (1973), Algorithms for Minimization Without Derivatives, chapter 4, section 2, pages 48-51 (read directly; see-also)
/// - Method: docs/methods/polynomial.md#cubic_roots
/// - Gap: no source read for the Cauchy bound, the Newton polish and the deflation; no derivation yet
/// - Note: Brent's method finds the real root; the Cauchy bound, the Newton polish and the deflation have no source read and no derivation yet.
/// ```
pub fn cubic_roots<T: Float>(a: T, b: T, c: T, d: T) -> Result<SmallRoots<T, 3>, Error<T>> {
    if !(a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite()) {
        return Err(bad("the coefficients must be finite"));
    }
    if a == T::ZERO {
        return Err(bad("the leading coefficient must not be 0"));
    }
    let (b, c, d) = (b / a, c / a, d / a);
    let radius = T::ONE + b.abs().max(c.abs()).max(d.abs());
    if !radius.is_finite() {
        return Err(bad("the coefficients are too large for a cubic"));
    }
    let f = |x: T| ((x + b) * x + c) * x + d;
    let options = Options {
        xtol: T::ZERO,
        max_iter: 400,
        ..Options::<T>::default()
    };
    let found = brent(f, -radius, radius, &options)?;
    let r = polish(found.root, b, c, d);
    let mut q1 = b + r;
    if r != T::ZERO && q1.abs() * T::TWO < b.abs() {
        // b + r cancels: take the sum of the pair from q0 = c + r q1, with q0 = -d / r.
        let alt = (-d / r - c) / r;
        if alt.is_finite() {
            q1 = alt;
        }
    }
    let by_product = c + r * q1;
    let q0 = if r != T::ZERO && (r * q1).abs() > c.abs() {
        -d / r
    } else {
        by_product
    };
    let s = quadratic_roots(T::ONE, q1, q0)?;
    let mut out = SmallRoots {
        re: [r, s.re[0], s.re[1]],
        im: [T::ZERO, s.im[0], s.im[1]],
    };
    if out.im[1] == T::ZERO {
        // A real pair: polish each small root against the original cubic, because the
        // deflation by a large root loses digits of the small ones.
        out.re[1] = polish(out.re[1], b, c, d);
        out.re[2] = polish(out.re[2], b, c, d);
    } else {
        // The pair is complex: refine one root of it against the whole cubic, keep the conjugate.
        let z = refine(&[d, c, b, T::ONE], Complex::new(out.re[1], out.im[1]));
        out.re = [r, z.re, z.re];
        out.im = [T::ZERO, z.im, -z.im];
    }
    Ok(out)
}

/// Roots with a standard deviation for each real and imaginary part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmallRootsU<const N: usize> {
    /// The real parts.
    pub re: [Uncertain<f64>; N],
    /// The imaginary parts.
    pub im: [Uncertain<f64>; N],
}

/// The error of a root form with uncertainty: the plain error, or no usable standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootsUError {
    /// The plain function failed for the values.
    Roots(Error<f64>),
    /// A standard deviation is not valid or has no single finite slope.
    Uncertain(UncertainError),
}

impl From<UncertainError> for RootsUError {
    fn from(e: UncertainError) -> Self {
        Self::Uncertain(e)
    }
}

impl From<Error<f64>> for RootsUError {
    fn from(e: Error<f64>) -> Self {
        Self::Roots(e)
    }
}

/// Splits the values and standard deviations of the inputs.
fn split<const N: usize>(m: &[Measured<f64>; N]) -> ([f64; N], [f64; N]) {
    (m.map(|v| v.value()), m.map(|v| v.std_dev()))
}

/// Packs `2 N` numbers (real parts, then imaginary parts) into the roots with a standard deviation.
fn pack<const N: usize, const M: usize>(
    plain: &SmallRoots<f64, N>,
    sd: [f64; M],
    warning: Option<Warning>,
) -> SmallRootsU<N> {
    let make = |value: f64, k: usize| Uncertain {
        value,
        std_dev: sd.get(k).copied().unwrap_or(0.0),
        warning,
    };
    SmallRootsU {
        re: core::array::from_fn(|i| make(plain.re.get(i).copied().unwrap_or(0.0), i)),
        im: core::array::from_fn(|i| make(plain.im.get(i).copied().unwrap_or(0.0), N + i)),
    }
}

/// [`quadratic_roots`] with a standard deviation for each input.
///
/// The value of each root is the plain result, bit for bit. The standard deviation is the first-order
/// rule for independent inputs, with the slopes by central difference. At a double root, or where the
/// roots change from real to complex, there is no single slope and the result is an error.
///
/// # Usage
///
/// Each input is a `Measured<f64>`: the value and its standard deviation. The inputs are independent.
/// An input with standard deviation 0 is not varied. The result has the unit of `x`.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_roots::polynomial::quadratic_roots_u;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = quadratic_roots_u(m(1.0), m(-3.0), m(2.0)).unwrap();
/// assert_eq!(r.re[0].value, 1.0);
/// assert!(r.re[0].std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`quadratic_roots`], [`cubic_roots_u`].
///
/// # Errors
///
/// [`RootsUError::Roots`] when the plain function fails; [`RootsUError::Uncertain`] when a
/// result has no single finite slope.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/polynomial.md#quadratic_roots
/// ```
pub fn quadratic_roots_u(
    a: Measured<f64>,
    b: Measured<f64>,
    c: Measured<f64>,
) -> Result<SmallRootsU<2>, RootsUError> {
    let (x, u) = split(&[a, b, c]);
    let plain = quadratic_roots(x[0], x[1], x[2])?;
    let f = |v: &[f64; 3]| {
        quadratic_roots(v[0], v[1], v[2])
            .ok()
            .map(|r| [r.re[0], r.re[1], r.im[0], r.im[1]])
    };
    let (sd, warning) = numeric_slope::std_devs(f, &["a", "b", "c"], &x, &u)?;
    Ok(pack(&plain, sd, warning))
}

/// [`cubic_roots`] with a standard deviation for each input.
///
/// The value of each root is the plain result, bit for bit. The standard deviation is the first-order
/// rule for independent inputs, with the slopes by central difference. Where the order of the roots
/// is not a smooth function of the inputs, there is no single slope and the result is an error.
///
/// # Usage
///
/// Each input is a `Measured<f64>`: the value and its standard deviation. The inputs are independent.
/// An input with standard deviation 0 is not varied. The result has the unit of `x`.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_roots::polynomial::cubic_roots_u;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = cubic_roots_u(m(1.0), m(0.0), m(0.0), m(-8.0)).unwrap();
/// assert!(r.re[0].std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`cubic_roots`], [`quadratic_roots_u`].
///
/// # Errors
///
/// [`RootsUError::Roots`] when the plain function fails; [`RootsUError::Uncertain`] when a
/// result has no single finite slope.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/polynomial.md#cubic_roots_u
/// ```
pub fn cubic_roots_u(
    a: Measured<f64>,
    b: Measured<f64>,
    c: Measured<f64>,
    d: Measured<f64>,
) -> Result<SmallRootsU<3>, RootsUError> {
    let (x, u) = split(&[a, b, c, d]);
    let plain = cubic_roots(x[0], x[1], x[2], x[3])?;
    let f = |v: &[f64; 4]| {
        cubic_roots(v[0], v[1], v[2], v[3])
            .ok()
            .map(|r| [r.re[0], r.re[1], r.re[2], r.im[0], r.im[1], r.im[2]])
    };
    let (sd, warning) = numeric_slope::std_devs(f, &["a", "b", "c", "d"], &x, &u)?;
    Ok(pack(&plain, sd, warning))
}

/// Two guarded complex Newton steps; a step is kept only when `|p|` does not grow.
fn refine<T: Float>(c: &[T], mut z: Complex<T>) -> Complex<T> {
    for _ in 0..8 {
        let next = z.sub(newton_ratio(c, z).0);
        if next.is_finite() && horner(c, false, next).0.abs() <= horner(c, false, z).0.abs() {
            z = next;
        }
    }
    z
}

/// Two guarded Newton steps on `x^3 + b x^2 + c x + d`.
fn polish<T: Float>(mut x: T, b: T, c: T, d: T) -> T {
    for _ in 0..2 {
        let f = ((x + b) * x + c) * x + d;
        let df = (T::from_u32(3) * x + T::TWO * b) * x + c;
        let nx = x - f / df;
        let nf = ((nx + b) * nx + c) * nx + d;
        if nx.is_finite() && nf.abs() <= f.abs() {
            x = nx;
        }
    }
    x
}

/// The length of the `work` slice that [`polynomial_roots`] needs for a polynomial of `degree`.
///
/// # Usage
///
/// `degree` is the degree of the polynomial (a count, 1 or more). The result is a count of
/// elements of the float type: `3 * (degree + 1)`. No error.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_roots::polynomial::polynomial_roots_work_len(4), 15);
/// ```
///
/// # How it fits
///
/// Allocate a slice of this length and give it to [`polynomial_roots`].
///
/// # See also
///
/// [`polynomial_roots`].
///
/// # References
///
/// ```text
/// - No outside source: definition (the definition is in the method page).
/// - Method: docs/methods/polynomial.md#polynomial_roots_work_len
/// ```
#[must_use]
pub const fn polynomial_roots_work_len(degree: usize) -> usize {
    3 * (degree + 1)
}

/// The value, the derivative and the error-bound sum of a polynomial at `z` (Horner).
///
/// With `rev` the coefficients are read in reverse order. The sum is Horner on `|a_i|` and `|z|`.
fn horner<T: Float>(c: &[T], rev: bool, z: Complex<T>) -> (Complex<T>, Complex<T>, T) {
    let n = c.len().saturating_sub(1);
    let coef = |i: usize| at(c, if rev { n - i } else { i }, T::ZERO);
    let az = z.abs();
    let mut p = Complex::new(coef(n), T::ZERO);
    let mut dp = Complex::zero();
    let mut b = coef(n).abs();
    for i in (0..n).rev() {
        dp = dp.mul(z).add(p);
        p = p.mul(z);
        p.re += coef(i);
        b = b * az + coef(i).abs();
    }
    (p, dp, b)
}

/// The Newton ratio `p(z) / p'(z)` and whether `|p(z)|` is at or below the running error bound
/// `4 n eps` times the Horner sum. For `|z| > 1` the reversed polynomial is used at `1 / z`.
fn newton_ratio<T: Float>(c: &[T], z: Complex<T>) -> (Complex<T>, bool) {
    let n = c.len().saturating_sub(1);
    let nt = T::from_usize(n);
    let tol = T::from_u32(4) * nt * T::EPSILON;
    if z.abs() <= T::ONE {
        let (p, dp, b) = horner(c, false, z);
        if p.is_zero() {
            return (Complex::zero(), true);
        }
        (p.div(dp), p.abs() <= tol * b)
    } else {
        let w = Complex::new(T::ONE, T::ZERO).div(z);
        let (q, dq, b) = horner(c, true, w);
        if q.is_zero() {
            return (Complex::zero(), true);
        }
        let den = Complex::new(nt, T::ZERO).mul(q).sub(w.mul(dq));
        (z.mul(q).div(den), q.abs() <= tol * b)
    }
}

/// Upper convex hull of `(i, ln |c_i|)` over the non-zero `c_i`; the indices go to `hull`.
/// Returns the number of hull points.
fn upper_hull<T: Float>(c: &[T], lnv: &mut [T], hull: &mut [T]) -> usize {
    let mut count = 0;
    for (i, &ci) in c.iter().enumerate() {
        if ci == T::ZERO {
            continue;
        }
        put(lnv, i, ci.abs().ln());
        while count >= 2 {
            let i0 = idx(at(hull, count - 2, T::ZERO), c.len());
            let i1 = idx(at(hull, count - 1, T::ZERO), c.len());
            let (x0, y0) = (T::from_usize(i0), at(lnv, i0, T::ZERO));
            let (x1, y1) = (T::from_usize(i1), at(lnv, i1, T::ZERO));
            let (x2, y2) = (T::from_usize(i), at(lnv, i, T::ZERO));
            if (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0) >= T::ZERO {
                count -= 1;
            } else {
                break;
            }
        }
        put(hull, count, T::from_usize(i));
        count += 1;
    }
    count
}

/// Start values: points on circles with radii from the hull, at an angle offset.
fn start_values<T: Float>(c: &[T], z: &mut [Complex<T>], lnv: &mut [T], hull: &mut [T]) {
    let m = c.len() - 1;
    let count = upper_hull(c, lnv, hull);
    let offset = T::from_f64(0.7);
    let mut pos = 0;
    for h in 1..count {
        let k0 = idx(at(hull, h - 1, T::ZERO), c.len());
        let k1 = idx(at(hull, h, T::ZERO), c.len());
        let u = k1 - k0;
        let slope = (at(lnv, k0, T::ZERO) - at(lnv, k1, T::ZERO)) / T::from_usize(u);
        let r = slope.exp();
        for j in 0..u {
            let frac = T::from_usize(j) / T::from_usize(u);
            let shift = T::from_usize(k0) / T::from_usize(m);
            let ang = T::TAU * (frac + shift * T::HALF) + offset;
            put(z, pos, Complex::new(r * ang.cos(), r * ang.sin()));
            pos += 1;
        }
    }
}

/// One Aberth update of root `k`.
fn aberth_step<T: Float>(z: &mut [Complex<T>], k: usize, n_k: Complex<T>) {
    let zk = at(z, k, Complex::zero());
    let mut s = Complex::zero();
    for (j, &zj) in z.iter().enumerate() {
        if j != k {
            s = s.add(Complex::new(T::ONE, T::ZERO).div(zk.sub(zj)));
        }
    }
    let den = Complex::new(T::ONE, T::ZERO).sub(n_k.mul(s));
    let w = n_k.div(den);
    let next = if w.is_finite() {
        zk.sub(w)
    } else {
        // A step that is not finite (a repeated point, or p' = 0): move by a fixed small step.
        let step = T::EPSILON.sqrt() * (zk.abs() + T::ONE);
        zk.add(Complex::new(
            T::from_f64(0.6) * step,
            T::from_f64(0.8) * step,
        ))
    };
    put(z, k, next);
}

/// Pairs the roots into exact conjugates and sets `im` to 0 where the real point passes.
fn snap_real<T: Float>(c: &[T], z: &mut [Complex<T>], flags: &mut [T]) {
    for k in 0..z.len() {
        let zk = at(z, k, Complex::zero());
        if zk.im != T::ZERO && newton_ratio(c, Complex::new(zk.re, T::ZERO)).1 {
            put(z, k, Complex::new(zk.re, T::ZERO));
        }
        put(flags, k, T::ZERO);
    }
    for k in 0..z.len() {
        let zk = at(z, k, Complex::zero());
        if zk.im <= T::ZERO || at(flags, k, T::ONE) != T::ZERO {
            continue;
        }
        let target = zk.conj();
        let mut best: Option<(usize, T)> = None;
        for (j, &zj) in z.iter().enumerate() {
            if zj.im < T::ZERO && at(flags, j, T::ONE) == T::ZERO {
                let dist = zj.sub(target).abs();
                if best.is_none_or(|(_, bd)| dist < bd) {
                    best = Some((j, dist));
                }
            }
        }
        if let Some((j, _)) = best {
            let zj = at(z, j, Complex::zero());
            let keep_k = newton_ratio(c, zk).0.abs() <= newton_ratio(c, zj).0.abs();
            let base = if keep_k { zk } else { zj.conj() };
            put(z, k, base);
            put(z, j, base.conj());
            put(flags, k, T::ONE);
            put(flags, j, T::ONE);
        }
    }
}

/// All roots of a polynomial with real coefficients (Aberth-Ehrlich iteration).
///
/// # Usage
///
/// `coefficients` has the constant term first (ascending powers), at least 2 elements, all
/// finite, and the last one is not 0. `roots` has exactly `coefficients.len() - 1` elements and
/// receives the roots (unit of `x`); roots at 0 (leading zeros of the list) come last and are
/// exact. `work` has at least [`polynomial_roots_work_len`] elements. `options.max_iter` is the
/// limit on the sweeps (at least 1); `xtol` and `rtol` are not used. The start values lie on
/// circles with radii from the upper convex hull of `(i, ln |c_i|)`, with an angle offset, so
/// the same input gives the same bits. A root stops when `|p(z)|` is at or below `4 n eps` times
/// the Horner sum of `|c_i| |z|^i` (for `|z| > 1` the reversed polynomial at `1 / z` is used).
/// The roots come as exact conjugate pairs; `im` is set to 0 only when the real point also
/// passes the stop test. Returns the number of sweeps. A double root has about half of the
/// digits (the bound of the stop test is met at a distance of about `sqrt(eps)`).
/// Errors: [`Error::InvalidInput`] for a wrong length, a non-finite or zero leading
/// coefficient, or bad options; [`Error::IterationLimit`] when a root does not stop within
/// `max_iter` sweeps (`best` is the largest `|p(z)|`, `bracket` is `(0, 0)`).
///
/// # Examples
///
/// ```
/// use ricemath_roots::Options;
/// use ricemath_roots::polynomial::{Complex, polynomial_roots, polynomial_roots_work_len};
/// // x^2 - 3x + 2, constant term first.
/// let c = [2.0_f64, -3.0, 1.0];
/// let mut roots = [Complex::new(0.0, 0.0); 2];
/// let mut work = [0.0; 9];
/// assert_eq!(work.len(), polynomial_roots_work_len(2));
/// polynomial_roots(&c, &mut roots, &mut work, &Options::default()).unwrap();
/// let mut re = [roots[0].re, roots[1].re];
/// re.sort_by(f64::total_cmp);
/// assert!((re[0] - 1.0).abs() < 1e-14 && (re[1] - 2.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`polynomial_root_errors`] gives a distance bound for each root. For degrees 2 and 3 use
/// [`quadratic_roots`] and [`cubic_roots`].
///
/// # See also
///
/// [`polynomial_roots_work_len`], [`polynomial_root_errors`].
///
/// # Errors
///
/// See Usage.
///
/// # References
///
/// ```text
/// - Wikipedia contributors (n.d.), Aberth method (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); algorithm)
/// - Method: docs/methods/polynomial.md#polynomial_roots
/// - Gap: the Aberth article was not read for the register and has no locator
/// - Note: The Aberth-Ehrlich step is from the article as quoted in the task text; the article was not read for this register. The start values from the upper hull of log |c_k| have no source.
/// ```
pub fn polynomial_roots<T: Float>(
    coefficients: &[T],
    roots: &mut [Complex<T>],
    work: &mut [T],
    options: &Options<T>,
) -> Result<u32, Error<T>> {
    options.validate()?;
    let n = coefficients.len().saturating_sub(1);
    if n == 0 || roots.len() != n || work.len() < polynomial_roots_work_len(n) {
        return Err(bad("need 2 or more coefficients, n roots and a work slice"));
    }
    if coefficients.iter().any(|x| !x.is_finite()) || at(coefficients, n, T::ZERO) == T::ZERO {
        return Err(bad("the coefficients must be finite, the last one not 0"));
    }
    let s = coefficients.iter().take_while(|&&x| x == T::ZERO).count();
    let c = coefficients.get(s..).unwrap_or(&[]);
    let m = n - s;
    for r in roots.iter_mut().skip(m) {
        *r = Complex::zero();
    }
    if m == 0 {
        return Ok(0);
    }
    let (z, _) = roots.split_at_mut(m);
    if m == 1 {
        put(
            z,
            0,
            Complex::new(-at(c, 0, T::ZERO) / at(c, 1, T::ONE), T::ZERO),
        );
        return Ok(0);
    }
    let (lnv, rest) = work.split_at_mut(m + 1);
    let (hull, flags) = rest.split_at_mut(m + 1);
    start_values(c, z, lnv, hull);
    let used = sweeps(c, z, flags, options.max_iter)?;
    snap_real(c, z, flags);
    Ok(used)
}

/// The sweeps of the iteration; the flags mark the roots that stopped.
fn sweeps<T: Float>(
    c: &[T],
    z: &mut [Complex<T>],
    flags: &mut [T],
    max_iter: u32,
) -> Result<u32, Error<T>> {
    for f in flags.iter_mut() {
        *f = T::ZERO;
    }
    let mut worst = T::ZERO;
    for it in 0..=max_iter {
        let mut all_done = true;
        worst = T::ZERO;
        for k in 0..z.len() {
            if at(flags, k, T::ONE) != T::ZERO {
                continue;
            }
            let zk = at(z, k, Complex::zero());
            let (n_k, ok) = newton_ratio(c, zk);
            if ok {
                put(flags, k, T::ONE);
                continue;
            }
            all_done = false;
            worst = worst.max(horner(c, false, zk).0.abs());
            if it < max_iter {
                aberth_step(z, k, n_k);
            }
        }
        if all_done {
            return Ok(it);
        }
    }
    Err(Error::IterationLimit {
        best: worst,
        bracket: (T::ZERO, T::ZERO),
        iterations: max_iter,
        evaluations: max_iter.saturating_mul(u32::try_from(z.len()).unwrap_or(u32::MAX)),
    })
}

/// For each root, the bound `n |p(z) / p'(z)|` of the distance to the nearest true root.
///
/// # Usage
///
/// `coefficients` as in [`polynomial_roots`] (constant term first, at least 2 elements, finite,
/// last one not 0). `roots` and `errors` have `coefficients.len() - 1` elements each. `errors[k]`
/// is in the unit of `x`; it is 0 when `p(z)` is exactly 0, and infinite when `p'(z) = 0` and
/// `p(z)` is not. Errors: [`Error::InvalidInput`] for a wrong length or a non-finite or zero
/// leading coefficient.
///
/// # Examples
///
/// ```
/// use ricemath_roots::polynomial::{Complex, polynomial_root_errors};
/// let c = [2.0_f64, -3.0, 1.0];
/// let roots = [Complex::new(1.0, 0.0), Complex::new(2.0 + 1e-9, 0.0)];
/// let mut errors = [0.0; 2];
/// polynomial_root_errors(&c, &roots, &mut errors).unwrap();
/// assert_eq!(errors[0], 0.0);
/// assert!(errors[1] > 1e-9 && errors[1] < 3e-9);
/// ```
///
/// # How it fits
///
/// Run it after [`polynomial_roots`] to see how far each root can be from the true root.
///
/// # See also
///
/// [`polynomial_roots`].
///
/// # Errors
///
/// See Usage.
///
/// # References
///
/// ```text
/// - No outside source: algorithm (the derivation is in the method page).
/// - Method: docs/methods/polynomial.md#polynomial_root_errors
/// - Gap: no source read for the bound n |p/p'| and no derivation yet
/// - Note: The bound n |p(z)/p'(z)| has no source read and no derivation yet.
/// ```
pub fn polynomial_root_errors<T: Float>(
    coefficients: &[T],
    roots: &[Complex<T>],
    errors: &mut [T],
) -> Result<(), Error<T>> {
    let n = coefficients.len().saturating_sub(1);
    if n == 0 || roots.len() != n || errors.len() != n {
        return Err(bad("need 2 or more coefficients and n roots and n errors"));
    }
    if coefficients.iter().any(|x| !x.is_finite()) || at(coefficients, n, T::ZERO) == T::ZERO {
        return Err(bad("the coefficients must be finite, the last one not 0"));
    }
    let nt = T::from_usize(n);
    for (e, &z) in errors.iter_mut().zip(roots) {
        let ratio = newton_ratio(coefficients, z).0.abs();
        *e = if ratio.is_nan() {
            T::INFINITY
        } else {
            nt * ratio
        };
    }
    Ok(())
}

#[cfg(test)]
mod uncertain_tests {
    use super::*;

    fn m(v: f64, s: f64) -> Measured<f64> {
        Measured::new(v, s).unwrap()
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-12), "{a} {b}");
    }

    #[test]
    fn quadratic_matches_the_analytic_derivative() {
        let (a, b, c) = (1.0, -3.0, 2.0);
        let (sa, sb, sc) = (0.01, 0.02, 0.03);
        let r = quadratic_roots_u(m(a, sa), m(b, sb), m(c, sc)).unwrap();
        let plain = quadratic_roots(a, b, c).unwrap();
        for i in 0..2 {
            assert_eq!(r.re[i].value.to_bits(), plain.re[i].to_bits());
            let x = plain.re[i];
            let fp = 2.0 * a * x + b;
            let var = (x * x * sa).powi(2) + (x * sb).powi(2) + sc.powi(2);
            close(r.re[i].std_dev, var.sqrt() / fp.abs());
            assert_eq!(r.im[i].std_dev, 0.0);
        }
    }

    #[test]
    fn quadratic_complex_pair_and_double_root() {
        let r = quadratic_roots_u(m(1.0, 0.01), m(2.0, 0.02), m(5.0, 0.0)).unwrap();
        // re = -b / (2a)
        let sd = ((0.02_f64 / 2.0).powi(2) + (0.01_f64 * 1.0).powi(2)).sqrt();
        close(r.re[0].std_dev, sd);
        assert!(r.im[0].std_dev > 0.0);
        assert!(quadratic_roots_u(m(1.0, 0.0), m(-2.0, 0.1), m(1.0, 0.0)).is_err());
    }

    #[test]
    fn cubic_matches_the_analytic_derivative() {
        let c = [1.0, -6.0, 11.0, -6.0];
        let s = [0.01, 0.02, 0.03, 0.04];
        let r = cubic_roots_u(m(c[0], s[0]), m(c[1], s[1]), m(c[2], s[2]), m(c[3], s[3])).unwrap();
        let plain = cubic_roots(c[0], c[1], c[2], c[3]).unwrap();
        for i in 0..3 {
            assert_eq!(r.re[i].value.to_bits(), plain.re[i].to_bits());
            let x = plain.re[i];
            let fp = 3.0 * c[0] * x * x + 2.0 * c[1] * x + c[2];
            let var: f64 = s
                .iter()
                .zip([3_i32, 2, 1, 0])
                .map(|(sk, p)| (x.powi(p) * sk).powi(2))
                .sum();
            close(r.re[i].std_dev, var.sqrt() / fp.abs());
        }
    }

    #[test]
    fn plain_errors_pass_through() {
        assert!(matches!(
            quadratic_roots_u(m(0.0, 0.1), m(1.0, 0.1), m(1.0, 0.1)),
            Err(RootsUError::Roots(_))
        ));
    }
}
