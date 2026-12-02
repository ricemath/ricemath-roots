use pyo3::{
    exceptions::{PyException, PyValueError},
    prelude::*,
};
use ricemath_roots::{Error, Float};
macro_rules! errors {
    ($($kind:ident: $base:ty),*) => { $(pyo3::create_exception!(ricemath_roots_pyo3, $kind, $base);)* };
}
errors!(RootsError: PyException, NoSignChangeError: RootsError, NonFiniteValueError: RootsError, InvalidInputError: RootsError, IterationLimitError: RootsError, LengthMismatchError: PyValueError);
pub(crate) fn convert<T: Float>(py: Python<'_>, error: Error<T>) -> PyErr {
    let build = || -> PyResult<PyErr> {
        macro_rules! failures {
            ($($variant:ident {$($field:ident),*} => $kind:ident, $status:literal, $name:literal; $($attr:ident = $value:expr),*);*) => {
                Ok(match error {
                    $(Error::$variant { $($field),* } => {
                        let exception = $kind::new_err(error.to_string());
                        let value = exception.value(py);
                        value.setattr("status", $status)?;
                        value.setattr("status_name", $name)?;
                        $(value.setattr(stringify!($attr), $value)?;)*
                        exception
                    },)*
                    _ => RootsError::new_err("unknown solver error"),
                })
            };
        }
        failures!(
            NoSignChange {lo, hi, f_lo, f_hi} => NoSignChangeError, 1, "no_sign_change"; lo = lo.to_f64(), hi = hi.to_f64(), f_lo = f_lo.to_f64(), f_hi = f_hi.to_f64();
            NonFiniteValue {x, value} => NonFiniteValueError, 2, "non_finite_value"; x = x.to_f64(), value = value.to_f64();
            InvalidInput {reason} => InvalidInputError, 3, "invalid_input"; reason = reason;
            IterationLimit {best, bracket, iterations, evaluations} => IterationLimitError, 4, "iteration_limit"; best = best.to_f64(), lo = bracket.0.to_f64(), hi = bracket.1.to_f64(), iterations = iterations, evaluations = evaluations
        )
    };
    build().unwrap_or_else(core::convert::identity)
}
pub(crate) fn length(py: Python<'_>, a: usize, b: usize, out: usize) -> PyResult<()> {
    let error = LengthMismatchError::new_err("batch lengths differ");
    for (name, size) in [("a", a), ("b", b), ("out", out)] {
        error.value(py).setattr(name, size)?;
    }
    Err(error)
}
