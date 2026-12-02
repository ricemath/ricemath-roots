use crate::{
    errors,
    types::{Bracket, Options, Solution},
};
use pyo3::prelude::*;
use ricemath_roots::{Error, Float};

fn run<T: Float, R>(
    f: &Bound<'_, PyAny>,
    count: u8,
    solve: impl FnOnce(&mut dyn FnMut(T) -> (T, T, T)) -> Result<R, Error<T>>,
) -> PyResult<R> {
    let mut failure = None;
    let result = solve(&mut |x: T| {
        let converted = if failure.is_some() {
            Ok((f64::NAN, f64::NAN, f64::NAN))
        } else {
            f.call1((x.to_f64(),)).and_then(|v| {
                if count > 1 && v.cast::<pyo3::types::PyTuple>()?.len() != usize::from(count) {
                    return Err(pyo3::exceptions::PyTypeError::new_err(
                        "callback tuple has the wrong length",
                    ));
                }
                match count {
                    1 => v.extract::<f64>().map(|v| (v, 0.0, 0.0)),
                    2 => v.extract::<(f64, f64)>().map(|(v, d)| (v, d, 0.0)),
                    _ => v.extract::<(f64, f64, f64)>(),
                }
            })
        };
        let (v, d, dd) = converted.unwrap_or_else(|error| {
            failure = Some(error);
            (f64::NAN, f64::NAN, f64::NAN)
        });
        (T::from_f64(v), T::from_f64(d), T::from_f64(dd))
    });
    if let Some(error) = failure {
        return Err(error);
    }
    result.map_err(|error| errors::convert(f.py(), error))
}
macro_rules! solver {
    ($name:ident, $float:ty, $core:ident, $count:literal, $select:expr $(, $x0:ident)?) => {
        #[pyfunction(signature = (f, a, b, $($x0,)? options=None))]
        pub(crate) fn $name(f: &Bound<'_, PyAny>, a: f64, b: f64, $($x0: f64,)? options: Option<&Options>) -> PyResult<Solution> {
            let o = options.map_or_else(ricemath_roots::Options::<$float>::default, Options::core);
            run(f, $count, |cb| ricemath_roots::$core(|x| ($select)(cb(x)), <$float>::from_f64(a), <$float>::from_f64(b), $(<$float>::from_f64($x0),)? &o)).map(Into::into)
        }
    };
}
macro_rules! pair {
    ($name:ident, $twin:ident, $count:literal, $select:expr $(, $x0:ident)?) => {
        solver!($name, f64, $name, $count, $select $(, $x0)?);
        solver!($twin, f32, $name, $count, $select $(, $x0)?);
    };
}
pair!(bisect, bisect_f32, 1, |v: (_, _, _)| v.0);
pair!(brent, brent_f32, 1, |v: (_, _, _)| v.0);
pair!(toms748, toms748_f32, 1, |v: (_, _, _)| v.0);
pair!(chandrupatla, chandrupatla_f32, 1, |v: (_, _, _)| v.0);
pair!(itp, itp_f32, 1, |v: (_, _, _)| v.0);
pair!(ridders, ridders_f32, 1, |v: (_, _, _)| v.0);
pair!(newton, newton_f32, 2, |v: (_, _, _)| (v.0, v.1), x0);
pair!(halley, halley_f32, 3, core::convert::identity, x0);
macro_rules! expand {
    ($name:ident, $float:ty) => {
        #[pyfunction(signature = (f, a, b, factor=2.0, max_steps=60))]
        pub(crate) fn $name(
            f: &Bound<'_, PyAny>,
            a: f64,
            b: f64,
            factor: f64,
            max_steps: u32,
        ) -> PyResult<Bracket> {
            run(f, 1, |cb| {
                ricemath_roots::expand_bracket(
                    |x| cb(x).0,
                    <$float>::from_f64(a),
                    <$float>::from_f64(b),
                    <$float>::from_f64(factor),
                    max_steps,
                )
            })
            .map(|r| Bracket {
                lo: r.lo.to_f64(),
                hi: r.hi.to_f64(),
                f_lo: r.f_lo.to_f64(),
                f_hi: r.f_hi.to_f64(),
                evaluations: r.evaluations,
            })
        }
    };
}
expand!(expand_bracket, f64);
expand!(expand_bracket_f32, f32);
