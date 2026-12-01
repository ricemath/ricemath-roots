//! Batch solvers: each lane gets the same bits as the scalar solver on its bracket. Lanes run
//! in chunks of at most [`BATCH_CHUNK`] on the stack; the heap is not used.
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
    /// The slices `a`, `b` and `out` differ in length.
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
        write!(
            f,
            "batch lengths differ: a has {a}, b has {b}, out has {out}"
        )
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
    fn idle() -> Self {
        let (x, v) = ([T::ZERO; 3], [T::ZERO; 3]);
        Self {
            live: false,
            x,
            v,
            iterations: 0,
            evaluations: 0,
        }
    }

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

    /// The start checks of the scalar solvers, with the evaluations at the ends.
    fn open(
        &mut self,
        method: Method,
        mut f: impl FnMut(T) -> T,
        (a, b): (T, T),
        options: &Options<T>,
    ) -> Option<Result<Root<T>, Error<T>>> {
        match start(&mut f, a, b, options, &mut self.evaluations) {
            Err(error) => Some(Err(error)),
            Ok(Start::Done(root)) => Some(Ok(root)),
            Ok(Start::Bracket { lo, hi, f_lo, f_hi }) => {
                self.live = true;
                (self.x, self.v) = match method {
                    Method::Bisect => ([lo, hi, T::ZERO], [f_lo, f_hi, T::ZERO]),
                    Method::Chandrupatla => ([hi, lo, lo], [f_hi, f_lo, f_lo]),
                };
                None
            }
        }
    }

    /// Stores the result of a lane that has ended.
    fn close(
        &mut self,
        end: Option<Result<Root<T>, Error<T>>>,
        out: &mut Result<Root<T>, Error<T>>,
    ) {
        if let Some(result) = end {
            *out = result;
            self.live = false;
        }
    }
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
        column
            .iter_mut()
            .zip(lanes)
            .for_each(|(slot, l)| *slot = field(l));
        column
    };
    let x = [column(|l| l.x[0]), column(|l| l.x[1]), column(|l| l.x[2])];
    let v = [column(|l| l.v[0]), column(|l| l.v[1]), column(|l| l.v[2])];
    let n = lanes.len();
    let x = x.each_ref().map(|s| s.get(..n).unwrap_or_default());
    let v = v.each_ref().map(|s| s.get(..n).unwrap_or_default());
    let (xtol, rtol) = (options.xtol, options.rtol);
    match method {
        Method::Bisect => {
            let ([lo, hi, _], [f_lo, f_hi, _]) = (x, v);
            kernel::bisect_propose(lo, hi, f_lo, f_hi, xtol, rtol, next, code);
        }
        Method::Chandrupatla => kernel::chandrupatla_propose(x, v, xtol, rtol, next, code),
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
    let mut storage = [Lane::idle(); BATCH_CHUNK];
    let lanes = storage.get_mut(..out.len()).unwrap_or_default();
    let ends = a.iter().zip(b);
    for (i, ((lane, out), (&a, &b))) in lanes.iter_mut().zip(&mut *out).zip(ends).enumerate() {
        let one = |x: T| {
            let mut value = [T::ZERO];
            f(first + i, &[x], &mut value);
            let [value] = value;
            value
        };
        let end = lane.open(method, one, (a, b), options);
        lane.close(end, out);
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
            if lane.live {
                lane.close(lane.finish(code, options.max_iter), out);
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
            if lane.live {
                let end = lane.update(method, x, value);
                lane.close(end, out);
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
    let (na, nb, n) = (a.len(), b.len(), out.len());
    if na != n || nb != n {
        return Err(BatchError::LengthMismatch {
            a: na,
            b: nb,
            out: n,
        });
    }
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for (i, (ends, out)) in chunks.zip(out.chunks_mut(BATCH_CHUNK)).enumerate() {
        solve_chunk(method, &mut f, i * BATCH_CHUNK, ends, options, out);
    }
    Ok(())
}
