//! Python bindings for scalar root finding.
mod errors;
mod solvers;
mod types;
use pyo3::prelude::*;
#[pymodule]
fn ricemath_roots_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<types::Options>()?;
    m.add_class::<types::Solution>()?;
    m.add_class::<types::Stop>()?;
    m.add_function(wrap_pyfunction!(types::default_options, m)?)?;
    m.add_function(wrap_pyfunction!(types::default_options_f32, m)?)?;
    m.add_function(wrap_pyfunction!(solvers::bisect, m)?)?;
    m.add_function(wrap_pyfunction!(solvers::bisect_f32, m)?)?;
    m.add("RootsError", m.py().get_type::<errors::RootsError>())?;
    m.add(
        "NoSignChangeError",
        m.py().get_type::<errors::NoSignChangeError>(),
    )?;
    m.add(
        "NonFiniteValueError",
        m.py().get_type::<errors::NonFiniteValueError>(),
    )?;
    m.add(
        "InvalidInputError",
        m.py().get_type::<errors::InvalidInputError>(),
    )?;
    m.add(
        "IterationLimitError",
        m.py().get_type::<errors::IterationLimitError>(),
    )?;
    m.add("__version__", ricemath_roots::VERSION)
}
