//! Batch solvers: each lane gets the same bits as the scalar solver on its bracket, with no heap.
//!
//! `f(first, xs, values)` writes `values[i]` for lane `first + i` at `xs[i]`. `xs` has at most
//! [`BATCH_CHUNK`] elements (it can be 1). A lane that has finished or never started is passed
//! `0`; its value is ignored and not counted in `evaluations`.

mod kernel;

use core::fmt;

use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, start};

/// The largest number of lanes of one call of the callback.
pub const BATCH_CHUNK: usize = 64;

/// Why a batch call did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices differ in length.
    LengthMismatch {
        /// The length of `a`.
        a: usize,
        /// The length of `b`.
        b: usize,
        /// The length of `out`.
        out: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch { a, b, out } = self;
        write!(f, "batch lengths differ: a {a}, b {b}, out {out}")
    }
}

impl core::error::Error for BatchError {}

/// The name of the kernel that the batch functions use: `"scalar"`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// [`crate::bisect()`] on every lane: `out[k]` is the result on `[a[k], b[k]]`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`], before any call of `f`; lane errors are in `out`.
///
/// ```
/// use ricemath_roots::{Error, Options, batch::bisect_batch};
/// let mut out = [Err(Error::InvalidInput { reason: "unset" })];
/// let f = |_, x: &[f64], v: &mut [f64]| v.iter_mut().zip(x).for_each(|(v, x)| *v = x - 1.5);
/// bisect_batch(f, &[0.0], &[2.0], &Options::default(), &mut out).unwrap();
/// assert!((out[0].unwrap().root - 1.5).abs() < 1e-11);
/// ```
pub fn bisect_batch<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError> {
    run(Method::Bisect, f, a, b, options, out)
}

/// [`crate::chandrupatla()`] on every lane: `out[k]` is the result on `[a[k], b[k]]`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`], before any call of `f`; lane errors are in `out`.
///
/// ```
/// use ricemath_roots::{Error, Options, batch::chandrupatla_batch};
/// let mut out = [Err(Error::InvalidInput { reason: "unset" })];
/// let f = |_, x: &[f64], v: &mut [f64]| v.iter_mut().zip(x).for_each(|(v, x)| *v = x - 1.5);
/// chandrupatla_batch(f, &[0.0], &[2.0], &Options::default(), &mut out).unwrap();
/// assert!((out[0].unwrap().root - 1.5).abs() < 1e-11);
/// ```
pub fn chandrupatla_batch<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError> {
    run(Method::Chandrupatla, f, a, b, options, out)
}

#[derive(Clone, Copy)]
enum Method {
    Bisect,
    Chandrupatla,
}

/// A chunk, one array per field: three points, then their values. Bisection holds `lo`, `hi`
/// and an unused point; Chandrupatla holds `a`, `b`, `c`.
type Columns<T> = [[T; BATCH_CHUNK]; 6];

fn gather<T: Float>(columns: &Columns<T>, i: usize) -> [T; 6] {
    columns
        .each_ref()
        .map(|c| c.get(i).copied().unwrap_or(T::ZERO))
}

fn scatter<T: Float>(columns: &mut Columns<T>, i: usize, lane: [T; 6]) {
    for (column, value) in columns.iter_mut().zip(lane) {
        if let Some(slot) = column.get_mut(i) {
            *slot = value;
        }
    }
}

/// Solves one chunk of at most [`BATCH_CHUNK`] lanes, the first one being lane `first`.
/// All live lanes have made the same number of iterations, so one counter serves each of them.
fn solve_chunk<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    method: Method,
    f: &mut F,
    first: usize,
    (a, b): (&[T], &[T]),
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) {
    let mut columns = [[T::ZERO; BATCH_CHUNK]; 6];
    let mut live = [false; BATCH_CHUNK];
    let lanes = out.iter_mut().zip(&mut live).zip(a.iter().zip(b));
    for (i, ((out, live), (&a, &b))) in lanes.enumerate() {
        let mut one = |x: T| {
            let mut value = [T::ZERO];
            f(first + i, &[x], &mut value);
            let [value] = value;
            value
        };
        match start(&mut one, a, b, options, &mut 0) {
            Err(error) => *out = Err(error),
            Ok(Start::Done(root)) => *out = Ok(root),
            Ok(Start::Bracket { lo, hi, f_lo, f_hi }) => {
                *live = true;
                let lane = match method {
                    Method::Bisect => [lo, hi, T::ZERO, f_lo, f_hi, T::ZERO],
                    Method::Chandrupatla => [hi, lo, lo, f_hi, f_lo, f_lo],
                };
                scatter(&mut columns, i, lane);
            }
        }
    }
    let n = out.len();
    let (mut next, mut values) = ([T::ZERO; BATCH_CHUNK], [T::ZERO; BATCH_CHUNK]);
    let mut code = [kernel::CONTINUE; BATCH_CHUNK];
    let next = next.get_mut(..n).unwrap_or_default();
    let values = values.get_mut(..n).unwrap_or_default();
    for iterations in 0..=options.max_iter {
        let [x0, x1, x2, v0, v1, v2] = columns
            .each_ref()
            .map(|c| c.get(..n).unwrap_or_default());
        let (xtol, rtol) = (options.xtol, options.rtol);
        match method {
            Method::Bisect => {
                kernel::bisect_propose([x0, x1, v0, v1], xtol, rtol, next, &mut code);
            }
            Method::Chandrupatla => {
                kernel::chandrupatla_propose([x0, x1, x2], [v0, v1, v2], xtol, rtol, next, &mut code);
            }
        }
        let lanes = out.iter_mut().zip(&mut live);
        for (i, ((out, live), (next, &code))) in lanes.zip(next.iter_mut().zip(&code)).enumerate() {
            if !*live {
                *next = T::ZERO;
                continue;
            }
            let [x0, x1, _, v0, v1, _] = gather(&columns, i);
            let (root, value) = if v0.abs() <= v1.abs() {
                (x0, v0)
            } else {
                (x1, v1)
            };
            let bracket = if x0 < x1 { (x0, x1) } else { (x1, x0) };
            let evaluations = iterations + 2;
            let done = |stop| Root {
                root,
                value,
                bracket,
                iterations,
                evaluations,
                stop,
            };
            *out = match code {
                kernel::TOLERANCE => Ok(done(Stop::Tolerance)),
                kernel::NO_PROGRESS => Ok(done(Stop::NoProgress)),
                _ if iterations == options.max_iter => Err(Error::IterationLimit {
                    best: root,
                    bracket,
                    iterations,
                    evaluations,
                }),
                _ => continue,
            };
            (*live, *next) = (false, T::ZERO);
        }
        if !live.contains(&true) {
            return;
        }
        f(first, next, values);
        let lanes = out.iter_mut().zip(&mut live);
        for (i, ((out, live), (&x, &value))) in lanes.zip(next.iter().zip(&*values)).enumerate() {
            if !*live {
                continue;
            }
            let [x0, x1, x2, v0, v1, v2] = gather(&columns, i);
            *out = if !value.is_finite() {
                Err(Error::NonFiniteValue { x, value })
            } else if value == T::ZERO {
                Ok(Root {
                    root: x,
                    value,
                    bracket: if x0 < x1 { (x0, x1) } else { (x1, x0) },
                    iterations: iterations + 1,
                    evaluations: iterations + 3,
                    stop: Stop::ExactZero,
                })
            } else {
                let flips = T::opposite_signs(v0, value);
                let lane = match method {
                    Method::Bisect if flips => [x0, x, x2, v0, value, v2],
                    Method::Bisect => [x, x1, x2, value, v1, v2],
                    Method::Chandrupatla if flips => [x, x0, x1, value, v0, v1],
                    Method::Chandrupatla => [x, x1, x0, value, v1, v0],
                };
                scatter(&mut columns, i, lane);
                continue;
            };
            *live = false;
        }
    }
}

fn run<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    method: Method,
    mut f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError> {
    if a.len() != out.len() || b.len() != out.len() {
        let (a, b, out) = (a.len(), b.len(), out.len());
        return Err(BatchError::LengthMismatch { a, b, out });
    }
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for (i, (ends, out)) in chunks.zip(out.chunks_mut(BATCH_CHUNK)).enumerate() {
        solve_chunk(method, &mut f, i * BATCH_CHUNK, ends, options, out);
    }
    Ok(())
}
