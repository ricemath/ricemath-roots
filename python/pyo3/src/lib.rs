//! Python bindings for scalar root finding.
mod batch;
mod errors;
mod keep;
mod solvers;
mod types;
use pyo3::prelude::*;
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! register {
        (classes: $($class:ident),*; functions: $($function:path),*; errors: $($error:ident),*) => {
            $(m.add_class::<types::$class>()?;)*
            $(m.add_function(wrap_pyfunction!($function, m)?)?;)*
            $(m.add(stringify!($error), m.py().get_type::<errors::$error>())?;)*
        };
    }
    register!(classes: Options, Solution, Bracket; functions: types::default_options, types::default_options_f32, solvers::bisect, solvers::bisect_f32, solvers::brent, solvers::brent_f32, solvers::toms748, solvers::toms748_f32, solvers::chandrupatla, solvers::chandrupatla_f32, solvers::itp, solvers::itp_f32, solvers::ridders, solvers::ridders_f32, solvers::newton, solvers::newton_f32, solvers::halley, solvers::halley_f32, solvers::expand_bracket, solvers::expand_bracket_f32, batch::bisect_batch, batch::bisect_batch_f32, batch::chandrupatla_batch, batch::chandrupatla_batch_f32, batch::batch_kernel; errors: RootsError, NoSignChangeError, NonFiniteValueError, InvalidInputError, IterationLimitError, LengthMismatchError);
    m.add("Stop", types::stop_enum(m.py())?)?;
    m.add("__version__", ricemath_roots::VERSION)
}
