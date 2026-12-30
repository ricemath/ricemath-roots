use pyo3::prelude::*;
use ricemath_roots::{Float, Options as CoreOptions};
macro_rules! record {
    ($name:ident, $python:literal; $($field:ident: $ty:ty),*) => {
        #[pyclass(name = $python, frozen, eq, get_all)]
        #[derive(Debug, Clone, PartialEq)]
        pub(crate) struct $name { $(pub(crate) $field: $ty),* }
        #[pymethods]
        impl $name {
            #[new]
            fn new($($field: $ty),*) -> Self { Self { $($field),* } }
            fn __repr__(slf: &Bound<'_, Self>) -> PyResult<String> {
                let mut parts: Vec<String> = Vec::new();
                $(parts.push(format!("{}={}", stringify!($field), slf.getattr(stringify!($field))?.repr()?));)*
                Ok(format!("{}({})", $python, parts.join(", ")))
            }
        }
    };
}
record!(Options, "Options"; xtol: f64, rtol: f64, max_iter: u32);
/// The result of a solver. `stop` is read back as a member of the Python `Stop` enum.
#[pyclass(name = "Root", frozen, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Solution {
    #[pyo3(get)]
    pub(crate) root: f64,
    #[pyo3(get)]
    pub(crate) value: f64,
    #[pyo3(get)]
    pub(crate) lo: f64,
    #[pyo3(get)]
    pub(crate) hi: f64,
    #[pyo3(get)]
    pub(crate) iterations: u32,
    #[pyo3(get)]
    pub(crate) evaluations: u32,
    pub(crate) stop: u32,
}
#[pymethods]
impl Solution {
    #[new]
    fn new(
        root: f64,
        value: f64,
        lo: f64,
        hi: f64,
        iterations: u32,
        evaluations: u32,
        stop: u32,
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
    fn __repr__(slf: &Bound<'_, Self>) -> PyResult<String> {
        let mut parts: Vec<String> = Vec::new();
        for name in [
            "root",
            "value",
            "lo",
            "hi",
            "iterations",
            "evaluations",
            "stop",
        ] {
            parts.push(format!("{name}={}", slf.getattr(name)?.repr()?));
        }
        Ok(format!("Root({})", parts.join(", ")))
    }
    #[getter]
    fn stop<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        stop_enum(py)?.call1((self.stop,))
    }
}
/// The one `Stop` enum of the package, defined in Python (`pyrmathroots._stop`).
pub(crate) fn stop_enum(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("pyrmathroots._stop")?.getattr("Stop")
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
#[pyfunction]
pub(crate) fn default_options() -> Options {
    Options::defaults::<f64>()
}
#[pyfunction]
pub(crate) fn default_options_f32() -> Options {
    Options::defaults::<f32>()
}

record!(Bracket, "Bracket"; lo: f64, hi: f64, f_lo: f64, f_hi: f64, evaluations: u32);
impl<T: Float> From<ricemath_roots::Root<T>> for Solution {
    fn from(r: ricemath_roots::Root<T>) -> Self {
        Self {
            root: r.root.to_f64(),
            value: r.value.to_f64(),
            lo: r.bracket.0.to_f64(),
            hi: r.bracket.1.to_f64(),
            iterations: r.iterations,
            evaluations: r.evaluations,
            stop: match r.stop {
                ricemath_roots::Stop::ExactZero => 1,
                ricemath_roots::Stop::Tolerance => 2,
                ricemath_roots::Stop::NoProgress => 3,
                _ => 0,
            },
        }
    }
}
