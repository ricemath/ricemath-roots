use pyo3::prelude::*;
use ricemath_roots::{Float, Options as CoreOptions, Root as CoreRoot, Stop as CoreStop};
macro_rules! record {
    ($name:ident, $python:literal; $($field:ident: $ty:ty),*) => {
        #[pyclass(name = $python, frozen, eq, get_all)]
        #[derive(Debug, Clone, PartialEq)]
        pub(crate) struct $name { $(pub(crate) $field: $ty),* }
        #[pymethods]
        impl $name {
            #[new]
            fn new($($field: $ty),*) -> Self { Self { $($field),* } }
        }
    };
}
record!(Options, "Options"; xtol: f64, rtol: f64, max_iter: u32);
record!(Solution, "Root"; root: f64, value: f64, lo: f64, hi: f64, iterations: u32, evaluations: u32, stop: Stop);
impl Options {
    pub(crate) fn core<T: Float>(&self) -> CoreOptions<T> {
        let mut options = CoreOptions::default();
        options.xtol = T::from_f64(self.xtol);
        options.rtol = T::from_f64(self.rtol);
        options.max_iter = self.max_iter;
        options
    }
    fn defaults<T: Float>() -> Self {
        let o = CoreOptions::<T>::default();
        Self::new(o.xtol.to_f64(), o.rtol.to_f64(), o.max_iter)
    }
}
#[pyclass(eq, eq_int, from_py_object, rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stop {
    None = 0,
    ExactZero = 1,
    Tolerance = 2,
    NoProgress = 3,
}
impl Solution {
    pub(crate) fn from_core<T: Float>(r: CoreRoot<T>) -> Self {
        let stop = match r.stop {
            CoreStop::ExactZero => Stop::ExactZero,
            CoreStop::Tolerance => Stop::Tolerance,
            CoreStop::NoProgress => Stop::NoProgress,
            _ => Stop::None,
        };
        Self::new(
            r.root.to_f64(),
            r.value.to_f64(),
            r.bracket.0.to_f64(),
            r.bracket.1.to_f64(),
            r.iterations,
            r.evaluations,
            stop,
        )
    }
}
#[pyfunction]
pub(crate) fn default_options() -> Options {
    Options::defaults::<f64>()
}
#[pyfunction]
pub(crate) fn default_options_f32() -> Options {
    Options::defaults::<f32>()
}
