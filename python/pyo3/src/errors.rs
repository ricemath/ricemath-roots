use pyo3::{exceptions::PyException, prelude::*};
use ricemath_roots::{Error, Float};
pyo3::create_exception!(ricemath_roots_pyo3, RootsError, PyException);
pyo3::create_exception!(ricemath_roots_pyo3, NoSignChangeError, RootsError);
pyo3::create_exception!(ricemath_roots_pyo3, NonFiniteValueError, RootsError);
pyo3::create_exception!(ricemath_roots_pyo3, InvalidInputError, RootsError);
pyo3::create_exception!(ricemath_roots_pyo3, IterationLimitError, RootsError);

pub(crate) fn convert<T: Float>(py: Python<'_>, error: Error<T>) -> PyErr {
    let build = || -> PyResult<PyErr> {
        macro_rules! exception {
            ($kind:ident, $status:literal, $name:literal, $($field:ident = $value:expr),*) => {{
                let exception = $kind::new_err(error.to_string());
                let value = exception.value(py);
                value.setattr("status", $status)?;
                value.setattr("status_name", $name)?;
                $(value.setattr(stringify!($field), $value)?;)*
                exception
            }};
        }
        Ok(match error {
            Error::NoSignChange { lo, hi, f_lo, f_hi } => exception!(
                NoSignChangeError,
                1,
                "no_sign_change",
                lo = lo.to_f64(),
                hi = hi.to_f64(),
                f_lo = f_lo.to_f64(),
                f_hi = f_hi.to_f64()
            ),
            Error::NonFiniteValue { x, value } => exception!(
                NonFiniteValueError,
                2,
                "non_finite_value",
                x = x.to_f64(),
                value = value.to_f64()
            ),
            Error::InvalidInput { reason } => {
                exception!(InvalidInputError, 3, "invalid_input", reason = reason)
            }
            Error::IterationLimit {
                best,
                bracket,
                iterations,
                evaluations,
            } => exception!(
                IterationLimitError,
                4,
                "iteration_limit",
                best = best.to_f64(),
                lo = bracket.0.to_f64(),
                hi = bracket.1.to_f64(),
                iterations = iterations,
                evaluations = evaluations
            ),
            _ => RootsError::new_err("unknown solver error"),
        })
    };
    match build() {
        Ok(error) | Err(error) => error,
    }
}
