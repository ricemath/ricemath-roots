//! Batch solvers: many independent brackets in one call, slices in and slices out.
//!
//! The scalar solver is the definition: each lane gets the same bits as [`crate::bisect()`] or
//! [`crate::chandrupatla()`] on that lane. Lanes run in chunks of at most [`BATCH_CHUNK`] on
//! the stack; nothing is allocated.
//!
//! # The callback
//!
//! `f(first, xs, values)` writes `values[i]` for lane `first + i` at `xs[i]`, for every `i`.
//! `xs` and `values` have the same length, at most [`BATCH_CHUNK`] (it can be 1). A lane that
//! has finished or never started is passed `0`; its value is ignored and not counted in
//! `evaluations`. The order of the calls is not part of the contract.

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
    /// The slices `a`, `b` and `out` do not have one common length.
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
        match self {
            Self::LengthMismatch { a, b, out } => write!(
                f,
                "batch lengths differ: a has {a}, b has {b}, out has {out}"
            ),
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the kernel that the batch functions use: `"scalar"`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// [`crate::bisect()`] on every lane: `out[k]` is the result on the bracket `[a[k], b[k]]`.
///
/// See the [module documentation](self) for the contract of `f`. Zero lanes make no call.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`], before any call of `f`, when `a`, `b` and `out` differ in
/// length. The errors of a lane are in `out`, as for [`crate::bisect()`].
///
/// # Example
///
/// ```
/// use ricemath_roots::{Options, batch::bisect_batch};
/// let targets = [2.0, 3.0];
/// let mut out = [Err(ricemath_roots::Error::InvalidInput { reason: "unset" }); 2];
/// let f = |first: usize, xs: &[f64], values: &mut [f64]| {
///     for ((x, v), t) in xs.iter().zip(values).zip(&targets[first..]) {
///         *v = x * x - t;
///     }
/// };
/// bisect_batch(f, &[0.0; 2], &[2.0; 2], &Options::default(), &mut out).unwrap();
/// assert!((out[1].unwrap().root - 3.0_f64.sqrt()).abs() < 1e-11);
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
/// See the [module documentation](self) for the contract of `f`. Zero lanes make no call.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`], before any call of `f`, when `a`, `b` and `out` differ in
/// length. The errors of a lane are in `out`, as for [`crate::chandrupatla()`].
///
/// # Example
///
/// ```
/// use ricemath_roots::{Options, batch::chandrupatla_batch};
/// let targets = [2.0, 3.0];
/// let mut out = [Err(ricemath_roots::Error::InvalidInput { reason: "unset" }); 2];
/// let f = |first: usize, xs: &[f64], values: &mut [f64]| {
///     for ((x, v), t) in xs.iter().zip(values).zip(&targets[first..]) {
///         *v = x * x - t;
///     }
/// };
/// chandrupatla_batch(f, &[0.0; 2], &[2.0; 2], &Options::default(), &mut out).unwrap();
/// assert!((out[0].unwrap().root - 2.0_f64.sqrt()).abs() < 1e-11);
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

/// The state of one lane. Bisection: `x` is `lo`, `hi`, unused. Chandrupatla: `a`, `b`, `c`.
#[derive(Clone, Copy)]
struct Lane<T> {
    live: bool,
    x: [T; 3],
    v: [T; 3],
    iterations: u32,
    evaluations: u32,
}

impl<T: Float> Lane<T> {
    fn bracket(&self) -> (T, T) {
        let [a, b, _] = self.x;
        if a < b { (a, b) } else { (b, a) }
    }

    /// The end with the smaller absolute value, and that value.
    fn best(&self) -> (T, T) {
        let ([a, b, _], [fa, fb, _]) = (self.x, self.v);
        if fa.abs() <= fb.abs() {
            (a, fa)
        } else {
            (b, fb)
        }
    }

    fn root(&self, (root, value): (T, T), stop: Stop) -> Root<T> {
        Root {
            root,
            value,
            bracket: self.bracket(),
            iterations: self.iterations,
            evaluations: self.evaluations,
            stop,
        }
    }

    /// The checks before an evaluation: the result of a lane that ends here.
    fn finish(&self, code: u8, max_iter: u32) -> Option<Result<Root<T>, Error<T>>> {
        match code {
            kernel::TOLERANCE => Some(Ok(self.root(self.best(), Stop::Tolerance))),
            kernel::NO_PROGRESS => Some(Ok(self.root(self.best(), Stop::NoProgress))),
            _ if self.iterations == max_iter => Some(Err(Error::IterationLimit {
                best: self.best().0,
                bracket: self.bracket(),
                iterations: self.iterations,
                evaluations: self.evaluations,
            })),
            _ => None,
        }
    }

    /// Takes the value at `x`: the result of a lane that ends here, else the new bracket.
    fn update(&mut self, method: Method, x: T, value: T) -> Option<Result<Root<T>, Error<T>>> {
        self.evaluations += 1;
        if !value.is_finite() {
            return Some(Err(Error::NonFiniteValue { x, value }));
        }
        if value == T::ZERO {
            return Some(Ok(self.root((x, value), Stop::ExactZero)));
        }
        let ([a, b, c], [fa, fb, fc]) = (self.x, self.v);
        (self.x, self.v) = match method {
            Method::Bisect if T::opposite_signs(fa, value) => ([a, x, c], [fa, value, fc]),
            Method::Bisect => ([x, b, c], [value, fb, fc]),
            Method::Chandrupatla if T::opposite_signs(fa, value) => ([x, a, b], [value, fa, fb]),
            Method::Chandrupatla => ([x, b, a], [value, fb, fa]),
        };
        None
    }
}

/// The start checks of one lane, with one-lane calls of `f`.
fn open<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    method: Method,
    f: &mut F,
    k: usize,
    (a, b): (T, T),
    options: &Options<T>,
    out: &mut Result<Root<T>, Error<T>>,
) -> Lane<T> {
    let mut lane = Lane {
        live: false,
        x: [T::ZERO; 3],
        v: [T::ZERO; 3],
        iterations: 0,
        evaluations: 0,
    };
    let mut one = |x: T| {
        let mut value = [T::ZERO];
        f(k, &[x], &mut value);
        let [value] = value;
        value
    };
    match start(&mut one, a, b, options, &mut lane.evaluations) {
        Err(error) => *out = Err(error),
        Ok(Start::Done(root)) => *out = Ok(root),
        Ok(Start::Bracket { lo, hi, f_lo, f_hi }) => {
            lane.live = true;
            (lane.x, lane.v) = match method {
                Method::Bisect => ([lo, hi, T::ZERO], [f_lo, f_hi, T::ZERO]),
                Method::Chandrupatla => ([hi, lo, lo], [f_hi, f_lo, f_lo]),
            };
        }
    }
    lane
}

/// Calls the kernel of the method on the lanes, gathered into one array per field.
fn propose<T: Float>(
    method: Method,
    lanes: &[Lane<T>],
    options: &Options<T>,
    next: &mut [T],
    code: &mut [u8],
) {
    let column = |field: fn(&Lane<T>) -> T| {
        let mut column = [T::ZERO; BATCH_CHUNK];
        for (slot, lane) in column.iter_mut().zip(lanes) {
            *slot = field(lane);
        }
        column
    };
    let n = lanes.len();
    let (a, b) = (column(|l| l.x[0]), column(|l| l.x[1]));
    let (fa, fb) = (column(|l| l.v[0]), column(|l| l.v[1]));
    let (xtol, rtol) = (options.xtol, options.rtol);
    match method {
        Method::Bisect => kernel::bisect_propose(
            a.get(..n).unwrap_or_default(),
            b.get(..n).unwrap_or_default(),
            fa.get(..n).unwrap_or_default(),
            fb.get(..n).unwrap_or_default(),
            xtol,
            rtol,
            next,
            code,
        ),
        Method::Chandrupatla => {
            let (c, fc) = (column(|l| l.x[2]), column(|l| l.v[2]));
            kernel::chandrupatla_propose(
                [&a, &b, &c].map(|s| s.get(..n).unwrap_or_default()),
                [&fa, &fb, &fc].map(|s| s.get(..n).unwrap_or_default()),
                xtol,
                rtol,
                next,
                code,
            );
        }
    }
}

/// Solves one chunk of at most [`BATCH_CHUNK`] lanes, the first one being lane `first`.
fn solve_chunk<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    method: Method,
    f: &mut F,
    first: usize,
    (a, b): (&[T], &[T]),
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) {
    let mut storage = [Lane {
        live: false,
        x: [T::ZERO; 3],
        v: [T::ZERO; 3],
        iterations: 0,
        evaluations: 0,
    }; BATCH_CHUNK];
    let lanes = storage.get_mut(..out.len()).unwrap_or_default();
    let ends = a.iter().zip(b);
    for (i, ((lane, out), (&a, &b))) in lanes.iter_mut().zip(&mut *out).zip(ends).enumerate() {
        *lane = open(method, f, first + i, (a, b), options, out);
    }
    let (mut next, mut values) = ([T::ZERO; BATCH_CHUNK], [T::ZERO; BATCH_CHUNK]);
    let mut code = [kernel::CONTINUE; BATCH_CHUNK];
    let next = next.get_mut(..lanes.len()).unwrap_or_default();
    let values = values.get_mut(..lanes.len()).unwrap_or_default();
    let code = code.get_mut(..lanes.len()).unwrap_or_default();
    while lanes.iter().any(|l| l.live) {
        propose(method, lanes, options, next, code);
        let steps = lanes.iter_mut().zip(&mut *out);
        for ((lane, out), (next, &code)) in steps.zip(next.iter_mut().zip(&*code)) {
            if lane.live
                && let Some(result) = lane.finish(code, options.max_iter)
            {
                *out = result;
                lane.live = false;
            }
            if lane.live {
                lane.iterations += 1;
            } else {
                *next = T::ZERO;
            }
        }
        if !lanes.iter().any(|l| l.live) {
            break;
        }
        f(first, next, values);
        let steps = lanes.iter_mut().zip(&mut *out);
        for ((lane, out), (&x, &value)) in steps.zip(next.iter().zip(&*values)) {
            if lane.live
                && let Some(result) = lane.update(method, x, value)
            {
                *out = result;
                lane.live = false;
            }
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
        return Err(BatchError::LengthMismatch {
            a: a.len(),
            b: b.len(),
            out: out.len(),
        });
    }
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for (n, ((a, b), out)) in chunks.zip(out.chunks_mut(BATCH_CHUNK)).enumerate() {
        solve_chunk(method, &mut f, n * BATCH_CHUNK, (a, b), options, out);
    }
    Ok(())
}
