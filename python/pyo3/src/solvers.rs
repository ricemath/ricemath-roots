use crate::{
    errors,
    types::{Options, Solution},
};
use pyo3::prelude::*;
use ricemath_roots::Float;

fn run<T: Float>(
    py: Python<'_>,
    f: &Bound<'_, PyAny>,
    a: f64,
    b: f64,
    options: Option<&Options>,
) -> PyResult<Solution> {
    let options = options.map_or_else(ricemath_roots::Options::<T>::default, Options::core);
    let mut failure = None;
    let result = ricemath_roots::bisect(
        |x: T| match f
            .call1((x.to_f64(),))
            .and_then(|value| value.extract::<f64>())
        {
            Ok(value) => T::from_f64(value),
            Err(error) => {
                if failure.is_none() {
                    failure = Some(error);
                }
                T::from_f64(f64::NAN)
            }
        },
        T::from_f64(a),
        T::from_f64(b),
        &options,
    );
    if let Some(error) = failure {
        return Err(error);
    }
    result
        .map(Solution::from_core)
        .map_err(|error| errors::convert(py, error))
}
#[pyfunction(signature = (f, a, b, options=None))]
pub(crate) fn bisect(
    py: Python<'_>,
    f: &Bound<'_, PyAny>,
    a: f64,
    b: f64,
    options: Option<&Options>,
) -> PyResult<Solution> {
    run::<f64>(py, f, a, b, options)
}
#[pyfunction(signature = (f, a, b, options=None))]
pub(crate) fn bisect_f32(
    py: Python<'_>,
    f: &Bound<'_, PyAny>,
    a: f64,
    b: f64,
    options: Option<&Options>,
) -> PyResult<Solution> {
    run::<f32>(py, f, a, b, options)
}
