//! Exact count and isolation of the real roots of a polynomial with integer coefficients.
//!
//! **Order of the coefficients.** As in [`crate::polynomial`], the coefficients are given with
//! the constant term first: `c[0] + c[1] x + ... + c[n] x^n`. The coefficients are `i64`; the
//! `_rational` forms take numerator and denominator arrays and first multiply by the least
//! common multiple of the denominators. All work is done in `i128` with checked operations: an
//! overflow gives [`SturmError::Overflow`], never a wrong count. The degree is at most
//! [`MAX_DEGREE`] (30). Nothing allocates; the work memory is on the stack (about 15 KB).
//!
//! Units: the roots and interval ends have the unit of `x`. Coefficients of `f64` are not
//! accepted in this version (a double has an exact value, but the scaled integers overflow
//! fast): a later step.
//!
//! Method (Sturm's theorem, source: article "Sturm's theorem" of Wikipedia, read on 2026-12-24,
//! `read: via` the task ROOTS-REAL-ROOT-COUNT-AND-ISOLATION-RS). For a square-free polynomial
//! `P` the Sturm sequence is `P0 = P`, `P1 = P'`, `P(i+1) = -rem(P(i-1), P(i))` until the
//! remainder is zero. With `V(x)` the number of sign changes of `P0(x), P1(x), ...` (zeros
//! dropped), the number of distinct real roots in `(a, b]` is `V(a) - V(b)`. At `+infinity` the
//! sign of a polynomial is the sign of its leading coefficient; at `-infinity` it is that sign
//! times `(-1)^degree`.
//!
//! Remainders by pseudo-division (derived for the task text, not read): for `B` of degree `m`
//! with leading coefficient `lc` and `A` of degree `n >= m`, `lc^(n-m+1) A = Q B + R`; the
//! true remainder has the sign of `R` times the sign of `lc^(n-m+1)`. Each sequence member is
//! divided by the greatest common divisor of its coefficients (a positive number, so the signs
//! stay). The Cauchy root bound `1 + max |c_k / c_n|` and the rule of Descartes are from
//! memory, not read.

use crate::{Error, Options, brent};
use core::fmt;

/// The largest degree that this module accepts.
pub const MAX_DEGREE: usize = 30;

const LEN: usize = MAX_DEGREE + 1;

/// A sequence member: `i128` coefficients, constant term first, unused entries 0.
pub type SturmPoly = [i128; LEN];

/// Why a function of this module gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SturmError {
    /// An argument is not valid: empty or zero polynomial, degree above [`MAX_DEGREE`], `a >= b`,
    /// a zero denominator, an output slice that is too short, or an interval without a root.
    InvalidInput {
        /// What is wrong.
        reason: &'static str,
    },
    /// An `i128` operation overflowed. The result is not known; no wrong number is given.
    Overflow,
}

impl fmt::Display for SturmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { reason } => write!(f, "invalid input: {reason}"),
            Self::Overflow => write!(f, "integer overflow in exact arithmetic"),
        }
    }
}

/// A refined root and the width of the interval that was reached.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefinedRoot {
    /// The root estimate, in the unit of `x`.
    pub root: f64,
    /// The width of the final bracket, in the unit of `x` (0 for an exact root).
    pub width: f64,
}

type Res<T> = Result<T, SturmError>;

fn bad<T>(reason: &'static str) -> Res<T> {
    Err(SturmError::InvalidInput { reason })
}

fn mul(a: i128, b: i128) -> Res<i128> {
    a.checked_mul(b).ok_or(SturmError::Overflow)
}

fn add(a: i128, b: i128) -> Res<i128> {
    a.checked_add(b).ok_or(SturmError::Overflow)
}

fn sub(a: i128, b: i128) -> Res<i128> {
    a.checked_sub(b).ok_or(SturmError::Overflow)
}

const ZERO: SturmPoly = [0; LEN];

fn at(p: &[i128], i: usize) -> i128 {
    p.get(i).copied().unwrap_or(0)
}

fn put(p: &mut [i128], i: usize, v: i128) {
    if let Some(x) = p.get_mut(i) {
        *x = v;
    }
}

fn degree(p: &SturmPoly) -> Option<usize> {
    (0..LEN).rev().find(|&i| at(p, i) != 0)
}

fn sign(x: i128) -> i32 {
    match x.cmp(&0) {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
    }
}

fn gcd_u(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Converts with the rounding of 4 limbs of 32 bits (no `as` cast of a wide integer).
fn to_f64(x: i128) -> f64 {
    let m = x.unsigned_abs();
    let mut acc = 0.0f64;
    for shift in [96u32, 64, 32, 0] {
        let limb = u32::try_from((m >> shift) & 0xFFFF_FFFF).unwrap_or(0);
        acc = acc * 4_294_967_296.0 + f64::from(limb);
    }
    if x < 0 { -acc } else { acc }
}

/// Divides by the content (a positive number). The sign stays.
fn primitive(p: &mut SturmPoly) -> Res<()> {
    let mut g = 0u128;
    for &x in p.iter() {
        g = gcd_u(g, x.unsigned_abs());
    }
    if g > 1 {
        let g = i128::try_from(g).map_err(|_| SturmError::Overflow)?;
        for x in p.iter_mut() {
            *x /= g;
        }
    }
    Ok(())
}

fn load(c: &[i128]) -> Res<SturmPoly> {
    if c.is_empty() {
        return bad("empty polynomial");
    }
    if c.len() > LEN {
        return bad("degree above 30");
    }
    let mut p = ZERO;
    for (d, &s) in p.iter_mut().zip(c) {
        *d = s;
    }
    if degree(&p).is_none() {
        return bad("zero polynomial");
    }
    Ok(p)
}

fn load_i64(c: &[i64]) -> Res<SturmPoly> {
    if c.len() > LEN {
        return bad("degree above 30");
    }
    let mut v = ZERO;
    for (d, &s) in v.iter_mut().zip(c) {
        *d = i128::from(s);
    }
    load(v.get(..c.len()).unwrap_or(&[]))
}

fn negate(p: &mut SturmPoly) {
    for x in p.iter_mut() {
        *x = -*x;
    }
}

fn derivative(p: &SturmPoly, d: usize) -> Res<SturmPoly> {
    let mut q = ZERO;
    for k in 1..=d {
        put(&mut q, k - 1, mul(at(p, k), k as i128)?);
    }
    Ok(q)
}

/// The sign-correct remainder of `a` by `b` (up to a positive factor), made primitive.
fn prem(a: &SturmPoly, b: &SturmPoly) -> Res<SturmPoly> {
    let (Some(n), Some(m)) = (degree(a), degree(b)) else {
        return bad("zero polynomial in division");
    };
    let mut r = *a;
    if n < m {
        primitive(&mut r)?;
        return Ok(r);
    }
    let lc = at(b, m);
    let mut s = 1i32;
    for i in (m..=n).rev() {
        let coef = at(&r, i);
        if coef == 0 {
            continue;
        }
        s *= sign(lc);
        let shift = i - m;
        for j in 0..=i {
            let t = if j >= shift {
                mul(coef, at(b, j - shift))?
            } else {
                0
            };
            let v = sub(mul(lc, at(&r, j))?, t)?;
            put(&mut r, j, v);
        }
        put(&mut r, i, 0);
        primitive(&mut r)?;
    }
    if s < 0 {
        negate(&mut r);
    }
    Ok(r)
}

/// Exact division `a / b`; `b` must divide `a`.
fn exact_div(a: &SturmPoly, b: &SturmPoly) -> Res<SturmPoly> {
    let (Some(n), Some(m)) = (degree(a), degree(b)) else {
        return bad("zero polynomial in division");
    };
    let mut r = *a;
    let mut q = ZERO;
    let lead = at(b, m);
    for i in (m..=n).rev() {
        let top = at(&r, i);
        if top == 0 {
            continue;
        }
        if top % lead != 0 {
            return Err(SturmError::Overflow);
        }
        let f = top / lead;
        put(&mut q, i - m, f);
        for j in 0..=m {
            let v = sub(at(&r, i - m + j), mul(f, at(b, j))?)?;
            put(&mut r, i - m + j, v);
        }
    }
    Ok(q)
}

/// The square-free part (primitive, sign of the leading coefficient kept) and its degree, and
/// the degree of the gcd of `p` and `p'`.
fn sqfree(p: &SturmPoly) -> Res<(SturmPoly, usize, usize)> {
    let d = degree(p).ok_or(SturmError::InvalidInput {
        reason: "zero polynomial",
    })?;
    let mut a = *p;
    primitive(&mut a)?;
    if d == 0 {
        return Ok((a, 0, 0));
    }
    let mut b = derivative(&a, d)?;
    primitive(&mut b)?;
    let mut g;
    // Euclid with pseudo-remainders: the last nonzero member is the gcd.
    let mut x = a;
    let mut y = b;
    loop {
        let r = prem(&x, &y)?;
        if degree(&r).is_none() {
            g = y;
            break;
        }
        x = y;
        y = r;
    }
    let dg = degree(&g).unwrap_or(0);
    if dg == 0 {
        return Ok((a, d, 0));
    }
    if at(&g, dg) < 0 {
        negate(&mut g);
    }
    let mut q = exact_div(&a, &g)?;
    primitive(&mut q)?;
    Ok((q, d - dg, dg))
}

struct Seq {
    p: [SturmPoly; LEN],
    len: usize,
}

fn build(c: &SturmPoly) -> Res<Seq> {
    let (s, d, _) = sqfree(c)?;
    let mut seq = Seq {
        p: [ZERO; LEN],
        len: 1,
    };
    let mut prev = ZERO;
    let mut cur = s;
    for (k, slot) in seq.p.iter_mut().enumerate() {
        *slot = cur;
        seq.len = k + 1;
        let next = if k == 0 {
            if d == 0 {
                break;
            }
            let mut d1 = derivative(&s, d)?;
            primitive(&mut d1)?;
            d1
        } else {
            let mut n = prem(&prev, &cur)?;
            if degree(&n).is_none() {
                break;
            }
            negate(&mut n);
            n
        };
        prev = cur;
        cur = next;
    }
    Ok(seq)
}

#[derive(Clone, Copy)]
enum Pt {
    NegInf,
    PosInf,
    /// `p / q` with `q > 0`.
    Rat(i128, i128),
}

fn sign_at(p: &SturmPoly, x: Pt) -> Res<i32> {
    let d = degree(p).unwrap_or(0);
    Ok(match x {
        Pt::PosInf => sign(at(p, d)),
        Pt::NegInf => sign(at(p, d)) * if d % 2 == 0 { 1 } else { -1 },
        Pt::Rat(num, den) => {
            // Homogeneous Horner: sum c_k num^k den^(d-k).
            let mut acc = at(p, d);
            let mut qp = 1i128;
            for k in (0..d).rev() {
                qp = mul(qp, den)?;
                acc = add(mul(acc, num)?, mul(at(p, k), qp)?)?;
            }
            sign(acc)
        }
    })
}

fn variations(seq: &Seq, x: Pt) -> Res<usize> {
    let mut last = 0;
    let mut v = 0;
    for p in seq.p.iter().take(seq.len) {
        let s = sign_at(p, x)?;
        if s == 0 {
            continue;
        }
        if last != 0 && s != last {
            v += 1;
        }
        last = s;
    }
    Ok(v)
}

fn count_between(seq: &Seq, a: Pt, b: Pt) -> Res<usize> {
    Ok(variations(seq, a)?.saturating_sub(variations(seq, b)?))
}

fn rat(num: i64, den: i64) -> Res<(i128, i128)> {
    if den == 0 {
        return bad("zero denominator");
    }
    let (n, d) = (i128::from(num), i128::from(den));
    Ok(if d < 0 { (-n, -d) } else { (n, d) })
}

/// The square-free part of `c` (the polynomial divided by the gcd of `c` and `c'`).
///
/// `out` receives the primitive integer coefficients (constant term first, sign of the leading
/// coefficient kept); it must hold `c.len()` entries. Returns the degree of the square-free
/// part. Errors: empty or zero polynomial, degree above 30, `out` too short, `Overflow`.
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::square_free_part;
/// let mut out = [0i128; 4];
/// let d = square_free_part(&[2, -3, 0, 1], &mut out).unwrap();
/// assert_eq!((d, &out[..3]), (2, &[-2, 1, 1][..]));
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`has_multiple_root`] tests for a repeated root.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#square_free_part
/// ```
pub fn square_free_part(c: &[i64], out: &mut [i128]) -> Result<usize, SturmError> {
    let p = load_i64(c)?;
    if out.len() < c.len() {
        return bad("output too short");
    }
    let (s, d, _) = sqfree(&p)?;
    for (o, v) in out.iter_mut().zip(s.iter()) {
        *o = *v;
    }
    for o in out.iter_mut().skip(LEN) {
        *o = 0;
    }
    Ok(d)
}

/// True when `c` has a root of multiplicity 2 or more (the gcd of `c` and `c'` has degree 1
/// or more). Errors as [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::has_multiple_root;
/// assert!(has_multiple_root(&[2, -3, 0, 1]).unwrap());
/// assert!(!has_multiple_root(&[-2, 0, 1]).unwrap());
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`square_free_part`] gives the polynomial without repeated roots.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#has_multiple_root
/// ```
pub fn has_multiple_root(c: &[i64]) -> Result<bool, SturmError> {
    let p = load_i64(c)?;
    Ok(sqfree(&p)?.2 >= 1)
}

/// The Sturm sequence of the square-free part of `c`, each member primitive (positive content
/// division only, so the signs are those of the sequence). `seq_out` has 31 members of 31
/// coefficients; the function writes the first `count` of them and returns `count`.
/// Errors as [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::sturm_sequence;
/// let mut seq = [[0i128; 31]; 31];
/// let n = sturm_sequence(&[-2, 0, 1], &mut seq).unwrap();
/// assert_eq!(n, 3);
/// assert_eq!(&seq[1][..2], &[0, 1]);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] uses the sequence.
///
/// # References
///
/// ```text
/// - Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also)
/// - Method: docs/methods/sturm.md#sturm_sequence
/// ```
pub fn sturm_sequence(c: &[i64], seq_out: &mut [SturmPoly; LEN]) -> Result<usize, SturmError> {
    let seq = build(&load_i64(c)?)?;
    *seq_out = seq.p;
    Ok(seq.len)
}

fn count_all(c: &SturmPoly) -> Res<usize> {
    let seq = build(c)?;
    count_between(&seq, Pt::NegInf, Pt::PosInf)
}

/// The number of distinct real roots of `c`, `V(-infinity) - V(+infinity)`.
/// Errors as [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::count_real_roots;
/// assert_eq!(count_real_roots(&[1, -3, 0, 1]).unwrap(), 3);
/// assert_eq!(count_real_roots(&[1, 0, 0, 0, 1]).unwrap(), 0);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] counts and [`real_roots`] finds the roots.
///
/// # References
///
/// ```text
/// - Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also)
/// - Method: docs/methods/sturm.md#count_real_roots
/// ```
pub fn count_real_roots(c: &[i64]) -> Result<usize, SturmError> {
    count_all(&load_i64(c)?)
}

/// Multiplies `num[i] / den[i]` by the lcm of the denominators; returns the integer
/// coefficients.
fn clear_denominators(num: &[i64], den: &[i64]) -> Res<([i128; LEN], usize)> {
    if num.len() != den.len() {
        return bad("numerator and denominator lengths differ");
    }
    if num.len() > LEN {
        return bad("degree above 30");
    }
    let mut l = 1i128;
    for &d in den {
        if d == 0 {
            return bad("zero denominator");
        }
        let d = i128::from(d).abs();
        let g = i128::try_from(gcd_u(l.unsigned_abs(), d.unsigned_abs()))
            .map_err(|_| SturmError::Overflow)?;
        l = mul(l / g, d)?;
    }
    let mut out = ZERO;
    for ((o, &n), &d) in out.iter_mut().zip(num).zip(den) {
        *o = mul(i128::from(n), l / i128::from(d))?;
    }
    Ok((out, num.len()))
}

/// [`count_real_roots`] for the coefficients `num[i] / den[i]`.
/// Errors: also a zero denominator or different lengths.
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::count_real_roots_rational;
/// // x^2 - 1/4
/// assert_eq!(count_real_roots_rational(&[-1, 0, 1], &[4, 1, 1]).unwrap(), 2);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] counts and [`real_roots`] finds the roots.
///
/// # References
///
/// Same method as [`crate::sturm::count_real_roots()`]; see its sources.
///
pub fn count_real_roots_rational(num: &[i64], den: &[i64]) -> Result<usize, SturmError> {
    let (v, n) = clear_denominators(num, den)?;
    count_all(&load(v.get(..n).unwrap_or(&[]))?)
}

fn count_in_seq(c: &SturmPoly, an: i64, ad: i64, bn: i64, bd: i64) -> Res<usize> {
    let (an, ad) = rat(an, ad)?;
    let (bn, bd) = rat(bn, bd)?;
    if mul(an, bd)? >= mul(bn, ad)? {
        return bad("a >= b");
    }
    let seq = build(c)?;
    count_between(&seq, Pt::Rat(an, ad), Pt::Rat(bn, bd))
}

/// The number of distinct real roots of `c` in the half-open interval `(a, b]` with
/// `a = a_num / a_den` and `b = b_num / b_den`. Errors: `a >= b`, a zero denominator, and
/// those of [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::count_real_roots_in;
/// assert_eq!(count_real_roots_in(&[-2, 0, 1], 0, 1, 2, 1).unwrap(), 1);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] counts and [`real_roots`] finds the roots.
///
/// # References
///
/// ```text
/// - Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also)
/// - Method: docs/methods/sturm.md#count_real_roots_in
/// ```
pub fn count_real_roots_in(
    c: &[i64],
    a_num: i64,
    a_den: i64,
    b_num: i64,
    b_den: i64,
) -> Result<usize, SturmError> {
    count_in_seq(&load_i64(c)?, a_num, a_den, b_num, b_den)
}

/// [`count_real_roots_in`] for the coefficients `num[i] / den[i]`.
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::count_real_roots_in_rational;
/// // x^2 - 1/4 has the root 1/2 in (0, 1]
/// assert_eq!(count_real_roots_in_rational(&[-1, 0, 1], &[4, 1, 1], 0, 1, 1, 1).unwrap(), 1);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] counts and [`real_roots`] finds the roots.
///
/// # References
///
/// Same method as [`crate::sturm::count_real_roots_in()`]; see its sources.
///
pub fn count_real_roots_in_rational(
    num: &[i64],
    den: &[i64],
    a_num: i64,
    a_den: i64,
    b_num: i64,
    b_den: i64,
) -> Result<usize, SturmError> {
    let (v, n) = clear_denominators(num, den)?;
    count_in_seq(
        &load(v.get(..n).unwrap_or(&[]))?,
        a_num,
        a_den,
        b_num,
        b_den,
    )
}

/// The number of distinct real roots in `(0, +infinity)`. Errors as [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::count_positive_roots;
/// assert_eq!(count_positive_roots(&[1, -3, 0, 1]).unwrap(), 2);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] counts and [`real_roots`] finds the roots.
///
/// # References
///
/// ```text
/// - Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also)
/// - Method: docs/methods/sturm.md#count_positive_roots
/// ```
pub fn count_positive_roots(c: &[i64]) -> Result<usize, SturmError> {
    let seq = build(&load_i64(c)?)?;
    count_between(&seq, Pt::Rat(0, 1), Pt::PosInf)
}

/// The number of distinct real roots in `(-infinity, 0)`. Errors as [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::count_negative_roots;
/// assert_eq!(count_negative_roots(&[1, -3, 0, 1]).unwrap(), 1);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_real_roots`] counts and [`real_roots`] finds the roots.
///
/// # References
///
/// ```text
/// - Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also)
/// - Method: docs/methods/sturm.md#count_negative_roots
/// ```
pub fn count_negative_roots(c: &[i64]) -> Result<usize, SturmError> {
    let seq = build(&load_i64(c)?)?;
    let upto_zero = count_between(&seq, Pt::NegInf, Pt::Rat(0, 1))?;
    let zero_root = usize::from(seq.p.first().map_or(0, |p| at(p, 0)) == 0);
    Ok(upto_zero - zero_root)
}

/// The number of sign changes of the coefficients (zeros dropped). By the rule of Descartes
/// this is an upper bound of the number of positive roots (counted with multiplicity), with the
/// same parity. An empty slice gives 0.
///
/// # Usage
///
/// Pass the integer coefficients with the constant term first. The count has no unit.
/// The function never fails.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::sign_changes;
/// assert_eq!(sign_changes(&[1, -3, 0, 1]), 2);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`count_positive_roots`] gives the exact count.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#sign_changes
/// ```
#[must_use]
pub fn sign_changes(c: &[i64]) -> usize {
    let mut last = 0i32;
    let mut n = 0;
    for &x in c {
        let s = sign(i128::from(x));
        if s == 0 {
            continue;
        }
        if last != 0 && s != last {
            n += 1;
        }
        last = s;
    }
    n
}

/// The Cauchy bound `1 + max_{k<n} |c_k / c_n|`: every root has `|x|` below it. The result is in
/// the unit of `x`. Errors: empty polynomial or zero leading coefficient (after dropping
/// leading zeros, a zero polynomial), degree above 30.
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::root_bound;
/// assert_eq!(root_bound(&[1, -3, 0, 1]).unwrap(), 4.0);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`isolate_real_roots`] uses this bound.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#root_bound
/// ```
pub fn root_bound(c: &[i64]) -> Result<f64, SturmError> {
    let p = load_i64(c)?;
    let d = degree(&p).unwrap_or(0);
    let lead = to_f64(at(&p, d).abs());
    let mut m = 0.0f64;
    for &x in p.iter().take(d) {
        let r = to_f64(x.abs()) / lead;
        if r > m {
            m = r;
        }
    }
    Ok(1.0 + m)
}

fn pow2(s: u32) -> f64 {
    f64::from_bits((1023 + u64::from(s)) << 52)
}

fn dyadic(p: i128, s: u32) -> f64 {
    to_f64(p) / pow2(s)
}

struct Iso<'a> {
    seq: &'a Seq,
    out: &'a mut [(f64, f64)],
    n: usize,
}

impl Iso<'_> {
    fn point(p: i128, s: u32) -> Res<Pt> {
        if s > 100 {
            return Err(SturmError::Overflow);
        }
        Ok(Pt::Rat(p, 1i128 << s))
    }

    fn run(&mut self, lo: i128, hi: i128, s: u32, k: usize) -> Res<()> {
        if k == 0 {
            return Ok(());
        }
        if k == 1 {
            let at_hi = sign_at(self.seq.p.first().unwrap_or(&ZERO), Self::point(hi, s)?)? == 0;
            let h = dyadic(hi, s);
            if let Some(o) = self.out.get_mut(self.n) {
                *o = if at_hi { (h, h) } else { (dyadic(lo, s), h) };
            }
            self.n += 1;
            return Ok(());
        }
        let (lo2, hi2) = (mul(lo, 2)?, mul(hi, 2)?);
        let mid = add(lo, hi)?;
        let left = count_between(self.seq, Self::point(lo2, s + 1)?, Self::point(mid, s + 1)?)?;
        self.run(lo2, mid, s + 1, left)?;
        self.run(mid, hi2, s + 1, k.saturating_sub(left))
    }
}

/// Isolating intervals of the distinct real roots of `c`, in rising order.
///
/// Starts with `(-B, B]`, `B` the next power of two above [`root_bound`], and halves at dyadic
/// points, counting with [`count_real_roots_in`], until each interval holds one root. Each
/// entry `(lo, hi)` is a half-open interval `(lo, hi]` with one root; the ends are exact
/// dyadic numbers when they fit 53 bits. A root exactly at a dyadic point `x` that ends an
/// interval is reported as the point interval `(x, x)`. `intervals_out` must hold the number of
/// roots (at most 30). Returns the number of roots. Errors: those of [`square_free_part`],
/// `intervals_out` too short, `Overflow` (the dyadic points need `x^n` in `i128`: close roots
/// of a high degree overflow).
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::isolate_real_roots;
/// let mut iv = [(0.0, 0.0); 4];
/// let n = isolate_real_roots(&[-2, 0, 1], &mut iv).unwrap();
/// assert_eq!(n, 2);
/// assert!(iv[0].0 < -1.41 && -1.41 < iv[0].1);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`refine_real_roots`] finishes the work; [`real_roots`] does both.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#isolate_real_roots
/// ```
pub fn isolate_real_roots(
    c: &[i64],
    intervals_out: &mut [(f64, f64)],
) -> Result<usize, SturmError> {
    let p = load_i64(c)?;
    let bound = root_bound(c)?;
    if bound >= 1e30 {
        return Err(SturmError::Overflow);
    }
    let seq = build(&p)?;
    let mut b = 1i128;
    while to_f64(b) <= bound {
        b *= 2;
    }
    let total = count_between(&seq, Pt::NegInf, Pt::PosInf)?;
    if intervals_out.len() < total {
        return bad("intervals_out too short");
    }
    let mut iso = Iso {
        seq: &seq,
        out: intervals_out,
        n: 0,
    };
    iso.run(-b, b, 0, total)?;
    Ok(iso.n)
}

/// True for 0.0 and -0.0.
fn is_zero(x: f64) -> bool {
    x.to_bits() << 1 == 0
}

fn horner(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, &k| acc * x + k)
}

/// Refines isolating intervals to roots with [`crate::brent()`] on the `f64` Horner value of the
/// square-free part of `c`.
///
/// Each interval is `(lo, hi]` with one simple root, as given by [`isolate_real_roots`].
/// `tolerance` is the absolute width in the unit of `x` (at least 0); the relative width is
/// 2 machine epsilons. `roots_out` receives, for each interval, the root and the reached width.
/// Returns the number of roots. Errors: `roots_out` too short, a `tolerance` that is NaN or
/// negative, an interval without a root, and those of [`square_free_part`].
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::{isolate_real_roots, refine_real_roots, RefinedRoot};
/// let c = [-2i64, 0, 1];
/// let mut iv = [(0.0, 0.0); 2];
/// isolate_real_roots(&c, &mut iv).unwrap();
/// let mut r = [RefinedRoot { root: 0.0, width: 0.0 }; 2];
/// refine_real_roots(&c, &iv, 0.0, &mut r).unwrap();
/// assert!((r[1].root - 2f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`isolate_real_roots`] makes the intervals; [`real_roots`] does both.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#refine_real_roots
/// ```
pub fn refine_real_roots(
    c: &[i64],
    intervals: &[(f64, f64)],
    tolerance: f64,
    roots_out: &mut [RefinedRoot],
) -> Result<usize, SturmError> {
    let p = load_i64(c)?;
    if roots_out.len() < intervals.len() {
        return bad("roots_out too short");
    }
    if tolerance.is_nan() || tolerance < 0.0 {
        return bad("tolerance is NaN or negative");
    }
    let (s, d, _) = sqfree(&p)?;
    let mut fa = [0.0f64; LEN];
    for (o, &v) in fa.iter_mut().zip(s.iter()) {
        *o = to_f64(v);
    }
    let f = fa.get(..=d).unwrap_or(&[]);
    let options = Options {
        xtol: tolerance,
        rtol: 2.0 * f64::EPSILON,
        max_iter: 200,
    };
    for (out, &(mut lo, mut hi)) in roots_out.iter_mut().zip(intervals) {
        if lo.is_nan() || hi.is_nan() || lo > hi {
            return bad("interval with lo > hi");
        }
        let mut fhi = horner(f, hi);
        if is_zero(hi - lo) || is_zero(fhi) {
            *out = RefinedRoot {
                root: hi,
                width: 0.0,
            };
            continue;
        }
        if is_zero(horner(f, lo)) {
            // The root at `lo` belongs to the neighbour interval: move `lo` inward.
            let mut found = None;
            for _ in 0..200 {
                let m = lo.midpoint(hi);
                let fm = horner(f, m);
                if is_zero(fm) {
                    found = Some(m);
                    break;
                }
                if (fm < 0.0) != (fhi < 0.0) {
                    lo = m;
                    break;
                }
                hi = m;
                fhi = fm;
            }
            if let Some(m) = found {
                *out = RefinedRoot {
                    root: m,
                    width: 0.0,
                };
                continue;
            }
        }
        match brent(|x| horner(f, x), lo, hi, &options) {
            Ok(r) => {
                *out = RefinedRoot {
                    root: r.root,
                    width: r.bracket.1 - r.bracket.0,
                }
            }
            // The bracket is as narrow as the `f64` Horner value allows: report it.
            Err(Error::IterationLimit { best, bracket, .. }) => {
                *out = RefinedRoot {
                    root: best,
                    width: bracket.1 - bracket.0,
                };
            }
            Err(Error::NoSignChange { .. }) => {
                return bad("interval has no sign change");
            }
            Err(_) => return bad("refinement failed"),
        }
    }
    Ok(intervals.len())
}

/// All distinct real roots of `c`: [`isolate_real_roots`] then [`refine_real_roots`] with
/// the tolerance 0 (the relative tolerance of 2 machine epsilons applies). `roots_out` must hold
/// the number of roots (at most 30). Returns the number of roots, in rising order. Errors as
/// both steps.
///
/// # Usage
///
/// Pass integer coefficients with the constant term first (see the module page).
/// The coefficients and points have the unit of the polynomial and of `x`.
///
/// # Errors
///
/// [`SturmError::InvalidInput`] for an invalid argument (see above); [`SturmError::Overflow`]
/// when an `i128` operation overflows.
///
/// # Examples
///
/// ```
/// use ricemath_roots::sturm::{real_roots, RefinedRoot};
/// let mut r = [RefinedRoot { root: 0.0, width: 0.0 }; 3];
/// assert_eq!(real_roots(&[1, -3, 0, 1], &mut r).unwrap(), 3);
/// assert!((r[1].root - 0.347_296_355_333_860_7).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Part of the exact count of real roots by Sturm sequences (see the module page).
///
/// # See also
///
/// [`isolate_real_roots`] and [`refine_real_roots`] are the two steps.
///
/// # References
///
/// ```text
/// - No outside source: derived (the derivation is in the method page).
/// - Method: docs/methods/sturm.md#real_roots
/// ```
pub fn real_roots(c: &[i64], roots_out: &mut [RefinedRoot]) -> Result<usize, SturmError> {
    let mut iv = [(0.0f64, 0.0f64); MAX_DEGREE];
    let n = isolate_real_roots(c, &mut iv)?;
    if roots_out.len() < n {
        return bad("roots_out too short");
    }
    refine_real_roots(c, iv.get(..n).unwrap_or(&[]), 0.0, roots_out)
}
