use pyo3::prelude::*;
use ricemath_roots::{Float, Options as CoreOptions, Root as CoreRoot, Stop as CoreStop};

#[pyclass(frozen, eq, get_all)]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Options {
    pub(crate) xtol: f64,
    pub(crate) rtol: f64,
    pub(crate) max_iter: u32,
}
#[pymethods]
impl Options {
    #[new]
    fn new(xtol: f64, rtol: f64, max_iter: u32) -> Self {
        Self {
            xtol,
            rtol,
            max_iter,
        }
    }
}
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
#[pyclass(eq, eq_int, rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stop {
    None = 0,
    ExactZero = 1,
    Tolerance = 2,
    NoProgress = 3,
}
#[pyclass(frozen, eq, get_all)]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Root {
    pub(crate) root: f64,
    pub(crate) value: f64,
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) iterations: u32,
    pub(crate) evaluations: u32,
    pub(crate) stop: Stop,
}
#[pymethods]
impl Root {
    #[new]
    fn new(
        root: f64,
        value: f64,
        lo: f64,
        hi: f64,
        iterations: u32,
        evaluations: u32,
        stop: Stop,
    ) -> Self {
        Self {
            root,
            value,
            lo,
            hi,
            iterations,
            evaluations,
            stop,
        }
    }
}
impl Root {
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
