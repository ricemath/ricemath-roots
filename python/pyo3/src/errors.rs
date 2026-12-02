use pyo3::{exceptions::PyException, prelude::*};
use ricemath_roots::{Error, Float};
pyo3::create_exception!(ricemath_roots_pyo3, RootsError, PyException);
pyo3::create_exception!(ricemath_roots_pyo3, NoSignChangeError, RootsError);
pyo3::create_exception!(ricemath_roots_pyo3, NonFiniteValueError, RootsError);
pyo3::create_exception!(ricemath_roots_pyo3, InvalidInputError, RootsError);
pyo3::create_exception!(ricemath_roots_pyo3, IterationLimitError, RootsError);

pub(crate) fn convert<T: Float>(py: Python<'_>, error: Error<T>) -> PyErr {
    let (exception, status, fields) = match error {
        Error::NoSignChange { lo, hi, f_lo, f_hi } => (
            NoSignChangeError::new_err(error.to_string()),
            1,
            vec![
                ("lo", lo.to_f64()),
                ("hi", hi.to_f64()),
                ("f_lo", f_lo.to_f64()),
                ("f_hi", f_hi.to_f64()),
            ],
        ),
        Error::NonFiniteValue { x, value } => (
            NonFiniteValueError::new_err(error.to_string()),
            2,
            vec![("x", x.to_f64()), ("value", value.to_f64())],
        ),
        Error::InvalidInput { reason } => {
            let exception = InvalidInputError::new_err(error.to_string());
            return attributes(py, exception, 3, &[], Some(reason), None);
        }
        Error::IterationLimit {
            best,
            bracket,
            iterations,
            evaluations,
        } => {
            let exception = IterationLimitError::new_err(error.to_string());
            return attributes(
                py,
                exception,
                4,
                &[
                    ("best", best.to_f64()),
                    ("lo", bracket.0.to_f64()),
                    ("hi", bracket.1.to_f64()),
                ],
                None,
                Some((iterations, evaluations)),
            );
        }
        _ => return RootsError::new_err("unknown solver error"),
    };
    attributes(py, exception, status, &fields, None, None)
}
fn attributes(
    py: Python<'_>,
    exception: PyErr,
    status: u32,
    fields: &[(&str, f64)],
    reason: Option<&str>,
    counts: Option<(u32, u32)>,
) -> PyErr {
    let set = || -> PyResult<()> {
        let value = exception.value(py);
        value.setattr("status", status)?;
        for &(name, number) in fields {
            value.setattr(name, number)?;
        }
        if let Some(reason) = reason {
            value.setattr("reason", reason)?;
        }
        if let Some((iterations, evaluations)) = counts {
            value.setattr("iterations", iterations)?;
            value.setattr("evaluations", evaluations)?;
        }
        Ok(())
    };
    match set() {
        Ok(()) => exception,
        Err(error) => error,
    }
}
