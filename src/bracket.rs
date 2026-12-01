//! Interval expansion: widen an interval around its centre until the function changes sign.
//!
//! Each step multiplies the width by `factor` and keeps the centre:
//! `lo = c - factor * (c - lo)`, `hi = c + factor * (hi - c)`. One step is two evaluations.
//!
//! Status: implemented. Row `ROOTS-BRACKET-EXPANSION`.
//!
//! Signature to write:
//!
//! ```text
//! pub fn expand_bracket<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, factor: T, max_steps: u32) -> Result<Bracket<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Behaviour reference: `scipy.optimize` `_bracket_root` (BSD-3-Clause,
//!   scipy/optimize/_bracket.py, scipy 1.16.3; its default growth factor is 2; read directly by
//!   the seed author, signature and parameter text only).
//!
//! Evaluation bound in the test: 2 + 2 * `max_steps` at most.

use crate::outcome::{Start, eval, start};
use crate::{Bracket, Error, Float, Options};

/// Widens an interval about its fixed centre until its ends bracket a root.
///
/// Accepts the ends in either order. An initial zero or sign change needs no
/// expansion; otherwise each step evaluates both newly expanded ends.
/// At most `2 + 2 * max_steps` function evaluations are made.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for non-finite ends (including expansion
/// overflow), or a non-finite factor or a factor at most one;
/// [`Error::NonFiniteValue`] for a non-finite function value; and
/// [`Error::NoSignChange`] if no zero or sign change is found within `max_steps`.
pub fn expand_bracket<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    factor: T,
    max_steps: u32,
) -> Result<Bracket<T>, Error<T>> {
    if !factor.is_finite() || factor <= T::ONE {
        return Err(Error::InvalidInput {
            reason: "factor must be finite and greater than one",
        });
    }
    let mut evaluations = 0;
    let (mut lo, mut hi, mut f_lo, mut f_hi) =
        match start(&mut f, a, b, &Options::default(), &mut evaluations) {
            Ok(Start::Done(root)) => {
                return Ok(Bracket {
                    lo: root.root,
                    hi: root.root,
                    f_lo: root.value,
                    f_hi: root.value,
                    evaluations,
                });
            }
            Ok(Start::Bracket { lo, hi, f_lo, f_hi }) => {
                return Ok(Bracket {
                    lo,
                    hi,
                    f_lo,
                    f_hi,
                    evaluations,
                });
            }
            Err(Error::NoSignChange { lo, hi, f_lo, f_hi }) => (lo, hi, f_lo, f_hi),
            Err(error) => return Err(error),
        };
    let centre = T::midpoint(lo, hi);
    for _ in 0..max_steps {
        lo = centre - factor * (centre - lo);
        hi = centre + factor * (hi - centre);
        if !lo.is_finite() || !hi.is_finite() {
            return Err(Error::InvalidInput {
                reason: "the expanded bracket ends must be finite",
            });
        }
        f_lo = eval(&mut f, lo, &mut evaluations)?;
        f_hi = eval(&mut f, hi, &mut evaluations)?;
        if f_lo == T::ZERO || f_hi == T::ZERO || T::opposite_signs(f_lo, f_hi) {
            return Ok(Bracket {
                lo,
                hi,
                f_lo,
                f_hi,
                evaluations,
            });
        }
    }
    Err(Error::NoSignChange { lo, hi, f_lo, f_hi })
}
