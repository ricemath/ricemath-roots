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
    /// The slices differ in length; the fields are the lengths of `a`, `b` and `out`.
    #[expect(missing_docs, reason = "named after the slices")]
    LengthMismatch { a: usize, b: usize, out: usize },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch { a, b, out } = self;
        write!(f, "batch lengths differ: a {a}, b {b}, out {out}")
    }
}

impl core::error::Error for BatchError {}
