use crate::{errors, types::Options};
use pyo3::{
    buffer::{Element, PyBuffer},
    exceptions::{PyBufferError, PyValueError},
    prelude::*,
    types::PyMemoryView,
};
use ricemath_roots::{BatchFloat, Error, Float, Scalar, batch as core_batch};

fn buffer<T: Element>(
    obj: &Bound<'_, PyAny>,
    name: &str,
    writable: bool,
    format: &[u8],
) -> PyResult<Option<PyBuffer<T>>> {
    // Empty exporters may use a null pointer, which PyBuffer rejects as unaligned.
    // Validate their metadata without acquiring a typed pointer to any elements.
    let view = PyMemoryView::from(obj)?;
    if view.getattr("nbytes")?.extract::<usize>()? == 0 {
        if !view.getattr("c_contiguous")?.extract::<bool>()?
            || (writable && view.getattr("readonly")?.extract::<bool>()?)
            || view.getattr("format")?.extract::<String>()?.as_bytes() != format
        {
            return Err(PyBufferError::new_err(format!(
                "{name}: invalid buffer format, layout or access"
            )));
        }
        return Ok(None);
    }
    let buffer = PyBuffer::get(obj)?;
    if !buffer.is_c_contiguous()
        || (writable && buffer.readonly())
        || buffer.format().to_bytes() != format
    {
        return Err(PyBufferError::new_err(format!(
            "{name}: invalid buffer format, layout or access"
        )));
    }
    Ok(Some(buffer))
}
fn run<T: BatchFloat + Element>(
    f: &Bound<'_, PyAny>,
    buffers: [&Bound<'_, PyAny>; 4],
    options: Option<&Options>,
    chandrupatla: bool,
    format: &[u8],
) -> PyResult<()> {
    let py = f.py();
    let [a, b, root, status] = buffers;
    let a = buffer::<T>(a, "a", false, format)?;
    let b = buffer::<T>(b, "b", false, format)?;
    let root = buffer::<T>(root, "out_root", true, format)?;
    let status = buffer::<i32>(status, "out_status", true, b"i")?;
    let a_len = a.as_ref().map_or(0, |buffer| buffer.item_count());
    let b_len = b.as_ref().map_or(0, |buffer| buffer.item_count());
    for n in [
        root.as_ref().map_or(0, |buffer| buffer.item_count()),
        status.as_ref().map_or(0, |buffer| buffer.item_count()),
    ] {
        if a_len != n || b_len != n {
            return errors::length(py, a_len, b_len, n);
        }
    }
    let (Some(a), Some(b), Some(root), Some(status)) = (a, b, root, status) else {
        return Ok(());
    };
    let (a, b) = (a.to_vec(py)?, b.to_vec(py)?);
    let mut out = vec![Err(Error::InvalidInput { reason: "unset" }); a.len()];
    let mut failure = None;
    let callback = |first: usize, xs: &[T], values: &mut [T]| {
        values.fill(T::from_f64(f64::NAN));
        if failure.is_some() {
            return;
        }
        let xs: Vec<f64> = xs.iter().map(|x| x.to_f64()).collect();
        let result = f
            .call1((first, xs))
            .and_then(|v| v.extract::<Vec<f64>>())
            .and_then(|v| {
                if v.len() == values.len() {
                    Ok(v)
                } else {
                    Err(PyValueError::new_err("callback returned the wrong length"))
                }
            });
        match result {
            Ok(v) => values
                .iter_mut()
                .zip(v)
                .for_each(|(out, v)| *out = T::from_f64(v)),
            Err(error) => failure = Some(error),
        }
    };
    let options = options.map_or_else(ricemath_roots::Options::<T>::default, Options::core);
    let result = if chandrupatla {
        core_batch::chandrupatla_batch(callback, &a, &b, &options, &mut out)
    } else {
        core_batch::bisect_batch(callback, &a, &b, &options, &mut out)
    };
    if let Some(error) = failure {
        return Err(error);
    }
    result.map_err(|error| PyValueError::new_err(error.to_string()))?;
    let roots: Vec<T> = out
        .iter()
        .map(|r| r.map_or(T::from_f64(f64::NAN), |r| r.root))
        .collect();
    let statuses: Vec<i32> = out
        .iter()
        .map(|r| match r {
            Ok(_) => 0,
            Err(Error::NoSignChange { .. }) => 1,
            Err(Error::NonFiniteValue { .. }) => 2,
            Err(Error::IterationLimit { .. }) => 4,
            _ => 3,
        })
        .collect();
    root.copy_from_slice(py, &roots)?;
    status.copy_from_slice(py, &statuses)
}
macro_rules! batch {
    ($($name:ident, $float:ty, $method:literal, $format:literal);*) => { $(
        #[pyfunction(signature = (f, a, b, out_root, out_status, options=None))]
        pub(crate) fn $name(
            f: &Bound<'_, PyAny>, a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>,
            out_root: &Bound<'_, PyAny>, out_status: &Bound<'_, PyAny>, options: Option<&Options>,
        ) -> PyResult<()> {
            run::<$float>(f, [a, b, out_root, out_status], options, $method, $format)
        }
    )* };
}
batch!(bisect_batch, f64, false, b"d"; bisect_batch_f32, f32, false, b"f";
    chandrupatla_batch, f64, true, b"d"; chandrupatla_batch_f32, f32, true, b"f");
#[pyfunction]
pub(crate) fn batch_kernel() -> &'static str {
    core_batch::batch_kernel()
}
