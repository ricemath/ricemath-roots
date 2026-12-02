//! Python bindings for scalar root finding.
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

mod errors {
    use pyo3::{exceptions::PyException, prelude::*};
    use ricemath_roots::{Error, Float};
    macro_rules! errors {
        ($($kind:ident: $base:ty),*) => { $(pyo3::create_exception!(ricemath_roots_pyo3, $kind, $base);)* };
    }
    errors!(RootsError: PyException, NoSignChangeError: RootsError, NonFiniteValueError: RootsError, InvalidInputError: RootsError, IterationLimitError: RootsError);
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
}

mod solvers {
    use crate::{
        errors,
        types::{Options, Solution as Root, Stop},
    };
    use pyo3::prelude::*;
    use ricemath_roots::{Float, Stop as CoreStop};
    fn run<T: Float>(
        f: &Bound<'_, PyAny>,
        ends: (f64, f64),
        o: Option<&Options>,
    ) -> PyResult<Root> {
        let options = o.map_or_else(ricemath_roots::Options::<T>::default, Options::core);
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
            T::from_f64(ends.0),
            T::from_f64(ends.1),
            &options,
        );
        if let Some(error) = failure {
            return Err(error);
        }
        result
            .map(|r| Root {
                root: r.root.to_f64(),
                value: r.value.to_f64(),
                lo: r.bracket.0.to_f64(),
                hi: r.bracket.1.to_f64(),
                iterations: r.iterations,
                evaluations: r.evaluations,
                stop: match r.stop {
                    CoreStop::ExactZero => Stop::ExactZero,
                    CoreStop::Tolerance => Stop::Tolerance,
                    CoreStop::NoProgress => Stop::NoProgress,
                    _ => Stop::None,
                },
            })
            .map_err(|error| errors::convert(f.py(), error))
    }
    macro_rules! solver {
        ($name:ident, $float:ty) => {
            #[pyfunction(signature = (f, a, b, options=None))]
            pub(crate) fn $name(
                f: &Bound<'_, PyAny>,
                a: f64,
                b: f64,
                options: Option<&Options>,
            ) -> PyResult<Root> {
                run::<$float>(f, (a, b), options)
            }
        };
    }
    solver!(bisect, f64);
    solver!(bisect_f32, f32);
}
