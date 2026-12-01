//! Scalar lane kernels (the reference for the vector kernels): one solver iteration up to the
//! evaluation, in the operation order of `src/bisect.rs` and `src/chandrupatla.rs`.
//! `next` is written only where `code` is [`CONTINUE`].

use crate::float::Float;
use crate::options::Options;

pub(crate) const CONTINUE: u8 = 0;
pub(crate) const TOLERANCE: u8 = 1;
pub(crate) const NO_PROGRESS: u8 = 2;

/// The options of the tolerance rule; the kernels do not read the iteration limit.
fn rule<T: Float>(xtol: T, rtol: T) -> Options<T> {
    let max_iter = 0;
    Options {
        xtol,
        rtol,
        max_iter,
    }
}

pub(crate) fn bisect_propose<T: Float>(
    [lo, hi, f_lo, f_hi]: [&[T]; 4],
    xtol: T,
    rtol: T,
    next: &mut [T],
    code: &mut [u8],
) {
    let options = rule(xtol, rtol);
    let inputs = lo.iter().zip(hi).zip(f_lo).zip(f_hi);
    for ((((&lo, &hi), &f_lo), &f_hi), (next, code)) in inputs.zip(next.iter_mut().zip(code)) {
        let x = if f_lo.abs() <= f_hi.abs() { lo } else { hi };
        let m = T::midpoint(lo, hi);
        *code = if options.converged(lo, hi, x) {
            TOLERANCE
        } else if !(lo < m && m < hi) {
            NO_PROGRESS
        } else {
            *next = m;
            CONTINUE
        };
    }
}

/// `points` are the slices `a`, `b`, `c` and `values` are `fa`, `fb`, `fc`.
pub(crate) fn chandrupatla_propose<T: Float>(
    [a, b, c]: [&[T]; 3],
    [fa, fb, fc]: [&[T]; 3],
    xtol: T,
    rtol: T,
    next: &mut [T],
    code: &mut [u8],
) {
    let options = rule(xtol, rtol);
    let inputs = a.iter().zip(b).zip(c).zip(fa).zip(fb).zip(fc);
    for ((((((&a, &b), &c), &fa), &fb), &fc), (next, code)) in inputs.zip(next.iter_mut().zip(code))
    {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        let x = if fa.abs() <= fb.abs() { a } else { b };
        if options.converged(lo, hi, x) {
            *code = TOLERANCE;
            continue;
        }
        if lo.next_up() == hi {
            *code = NO_PROGRESS;
            continue;
        }
        let mut t = T::HALF;
        let scale = fa.abs().max(fb.abs()).max(fc.abs());
        let (ya, yb, yc) = (fa / scale, fb / scale, fc / scale);
        let xi = (a - b) / (c - b);
        let phi = (ya - yb) / (yc - yb);
        if xi > T::ZERO && xi < T::ONE && phi > T::ONE - (T::ONE - xi).sqrt() && phi < xi.sqrt() {
            let candidate = ya / (ya - yb) * (yc / (yc - yb))
                + (c - a) / (b - a) * (ya / (ya - yc)) * (yb / (yb - yc));
            if candidate.is_finite() && candidate > T::ZERO && candidate < T::ONE {
                t = candidate;
            }
        }
        let margin = (options.tolerance(x) / (hi - lo)) * T::HALF;
        t = t.max(margin).min(T::ONE - margin);
        let mut point = if t == T::HALF {
            T::midpoint(a, b)
        } else {
            a * (T::ONE - t) + b * t
        };
        if point <= lo {
            point = lo.next_up();
        } else if point >= hi {
            point = hi.next_down();
        }
        *code = CONTINUE;
        *next = point;
    }
}
