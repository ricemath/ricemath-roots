//! Python bindings for scalar root finding.
mod errors;
mod solvers;
mod types;
use pyo3::prelude::*;
#[pymodule]
fn ricemath_roots_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! register {
        (classes: $($class:ident),*; functions: $($function:path),*; errors: $($error:ident),*) => {
            $(m.add_class::<types::$class>()?;)*
            $(m.add_function(wrap_pyfunction!($function, m)?)?;)*
            $(m.add(stringify!($error), m.py().get_type::<errors::$error>())?;)*
        };
    }
    register!(classes: Options, Solution, Stop; functions: types::default_options, types::default_options_f32, solvers::bisect, solvers::bisect_f32; errors: RootsError, NoSignChangeError, NonFiniteValueError, InvalidInputError, IterationLimitError);
    m.add("__version__", ricemath_roots::VERSION)
}
