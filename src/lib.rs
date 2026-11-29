//! One-dimensional root finding for `f32` and `f64`.
//!
//! Bracketing solvers take a closure `f` and a bracket `[a, b]` where `f` changes sign, and
//! return a [`Root`] with the final bracket, the counts and the reason why the run ended, or
//! an [`Error`]. Every solver takes the same [`Options`] (absolute and relative tolerance,
//! iteration limit) and is generic over the sealed trait [`Float`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today only [`bisect()`] is written. Each other solver module holds the description of the
//! solver that a row writes; the solvers are called by their module path, for example
//! `ricemath_roots::brent::brent`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_roots::{Options, Stop, bisect};
//! let r = bisect(|x: f64| x * x * x - 2.0 * x - 5.0, 2.0, 3.0, &Options::default()).unwrap();
//! assert_eq!(r.stop, Stop::Tolerance);
//! assert!((r.root - 2.0945514815423265).abs() < 1e-11);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod options;
mod outcome;

pub mod bisect;
pub mod bracket;
pub mod brent;
pub mod chandrupatla;
pub mod itp;
pub mod newton;
pub mod ridders;
pub mod toms748;

pub use float::Float;
pub use options::Options;
pub use outcome::{Bracket, Error, Root, Stop};

// Root-level re-exports of the solvers. A solver row adds nothing here: the last row of
// release 0.1 adds the re-exports of the solvers that the other rows wrote.
pub use bisect::bisect;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
