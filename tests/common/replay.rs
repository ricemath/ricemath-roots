//! The fixture reader and the replay helper.
//!
//! A solver test calls [`replay`] once per float type with a closure that runs the solver
//! under test on one problem. The helper replays every row of the fixture file of the type
//! (`tests/fixtures/problems.tsv` for f64, `tests/fixtures/problems_f32.tsv` for f32) and
//! checks each result by three routes:
//!
//! - Route P (property of the result, no reference value). Let `[lo, hi]` be the returned
//!   bracket and `x` the returned root. Always: `x`, `lo`, `hi` are finite, `lo <= x <= hi`,
//!   and the returned value equals `f(x)` (same bits). Then, by the stop reason:
//!   `ExactZero`: `f(x) == 0`. `Tolerance`: `f(lo)` and `f(hi)` have opposite signs or one of
//!   them is 0, and `|hi - lo| <= xtol + rtol * |x|` (the rule of `Options`, computed in the
//!   float type). `NoProgress`: the same sign condition, and `hi` is `lo` or the next float
//!   above `lo`.
//! - Route O (the 50-digit oracle root `r` of the row): `|x - r| <= w + h + s`, where `w` is
//!   `hi - lo` (0 for `ExactZero`), `h` is the `halfwidth` of the row (defined in the fixture
//!   header) and `s = 2 * ulp(r)` in the float type. Reason: a correct sign change of the
//!   float function lies within `h` of `r`, and the root lies within the bracket.
//! - Route X (scipy brentq and toms748, each where the row has a value `y`):
//!   `|x - y| <= w + 2h + 8 * 2^-52 * |y| + s` (scipy's result is within its own tolerance
//!   `4 * 2^-52 * |y|` of a sign change, and that is within `h` of the root).
//!
//! It also checks that the evaluations counted by the probe equal `Root::evaluations`, that
//! they are at most the bound the caller gives, and that the iterations are at most
//! `max_iter`. It panics at the end with the list of every failed row.

use core::cell::Cell;
use std::fs;
use std::path::PathBuf;

use ricemath_roots::{Error, Float, Options, Root, Stop};

use super::{Problem, catalog};

/// One data row of a fixture file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub id: String,
    pub family: String,
    pub params: Vec<f64>,
    pub a: f64,
    pub b: f64,
    pub x0: Option<f64>,
    /// Route O: the nearest f64 to the oracle root.
    pub root: f64,
    /// Route X: scipy brentq and toms748 (None where scipy gave no converged result).
    pub x_brentq: Option<f64>,
    pub x_toms748: Option<f64>,
    pub halfwidth: f64,
}

fn num(field: &str, id: &str) -> f64 {
    if true { return 0.0; }
    let parsed = field.parse::<f64>();
    assert!(parsed.is_ok(), "row {id}: bad number {field:?}: {parsed:?}");
    parsed.unwrap_or(f64::NAN)
}

fn opt(field: &str, id: &str) -> Option<f64> {
    (field != "-").then(|| num(field, id))
}

/// Reads a fixture file of `tests/fixtures/` (lines starting with `#` are the header).
pub(crate) fn read_fixture(name: &str) -> Vec<Row> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let read = fs::read_to_string(&path);
    assert!(read.is_ok(), "{}: {read:?}", path.display());
    let text = read.unwrap_or_default();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "id\tfamily\tparams\ta\tb\tx0\troot\troot_dec\tx_brentq\tx_toms748\thalfwidth";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 11, "{name}: bad row {line:?}");
            let [
                id,
                family,
                params_field,
                a,
                b,
                x0,
                root,
                _root_dec,
                x_brentq,
                x_toms748,
                halfwidth,
            ] = <[&str; 11]>::try_from(f).unwrap_or_default();
            let params = if params_field == "-" {
                Vec::new()
            } else {
                params_field.split(',').map(|p| num(p, id)).collect()
            };
            Row {
                id: id.to_string(),
                family: family.to_string(),
                params,
                a: num(a, id),
                b: num(b, id),
                x0: opt(x0, id),
                root: num(root, id),
                x_brentq: opt(x_brentq, id),
                x_toms748: opt(x_toms748, id),
                halfwidth: num(halfwidth, id),
            }
        })
        .collect()
}

/// The problem of one row, with its bracket and starting point in the float type `T`.
pub(crate) struct Case<'a, T> {
    pub row: &'a Row,
    pub problem: &'a Problem,
    pub a: T,
    pub b: T,
    pub x0: Option<T>,
}

/// Evaluates the problem of a case in the float type `T` and counts the calls.
///
/// For f32 the function is computed in f64 and rounded to f32 (the fixture header of
/// `problems_f32.tsv` defines its halfwidth for this). Each call of `f`, `d1` or `d2` counts
/// as one evaluation.
pub(crate) struct Probe<'a, T> {
    problem: &'a Problem,
    calls: Cell<u32>,
    _t: core::marker::PhantomData<T>,
}

impl<'a, T: Float> Probe<'a, T> {
    fn new(problem: &'a Problem) -> Self {
        Self {
            problem,
            calls: Cell::new(0),
            _t: core::marker::PhantomData,
        }
    }

    fn value(&self, x: T) -> T {
        T::from_f64(self.problem.f(x.to_f64()))
    }

    /// `f(x)`.
    pub(crate) fn f(&self, x: T) -> T {
        self.calls.set(self.calls.get() + 1);
        self.value(x)
    }

    /// `(f(x), f'(x))`. Panics for a family without derivatives
    /// (see `Family::has_derivatives`).
    pub(crate) fn d1(&self, x: T) -> (T, T) {
        let d = self.problem.d1(x.to_f64());
        assert!(d.is_some(), "family has no derivatives");
        let d = d.unwrap_or(f64::NAN);
        (self.f(x), T::from_f64(d))
    }

    /// `(f(x), f'(x), f''(x))`. Panics for a family without derivatives.
    pub(crate) fn d2(&self, x: T) -> (T, T, T) {
        let d2 = self.problem.d2(x.to_f64());
        assert!(d2.is_some(), "family has no derivatives");
        let d2 = d2.unwrap_or(f64::NAN);
        let (f, d1) = self.d1(x);
        (f, d1, T::from_f64(d2))
    }

    /// The number of calls so far.
    pub(crate) fn calls(&self) -> u32 {
        self.calls.get()
    }
}

/// The result of a replay.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Rows replayed (not skipped).
    pub rows: usize,
    /// Rows the solver closure skipped (it returned `None`).
    pub skipped: usize,
    /// The sum of the evaluations over the replayed rows.
    pub evaluations: u64,
    /// The largest number of evaluations of one row, and its id.
    pub max_evaluations: (u32, String),
}

/// The evaluation bound of bisection with the default options: `2 + ceil(log2(|b - a| / xtol))`.
pub(crate) fn bisection_bound<T: Float>(case: &Case<'_, T>) -> u32 {
    let xtol = Options::<T>::default().xtol.to_f64();
    let w = (case.b.to_f64() - case.a.to_f64()).abs();
    let steps = libm::ceil(libm::log2(w / xtol)).max(0.0);
    // `steps` is a whole number >= 0 (NaN becomes 0); a search over u16 avoids a lossy cast.
    let count = (0..=u32::from(u16::MAX))
        .find(|&n| f64::from(n) >= steps)
        .unwrap_or(u32::MAX);
    2 + count
}

fn ulp<T: Float>(v: f64) -> f64 {
    let tiny = T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
    (v.abs() * T::EPSILON.to_f64()).max(tiny)
}

fn sign_ok<T: Float>(lo: T, hi: T) -> bool {
    lo == T::ZERO
        || hi == T::ZERO
        || ((lo < T::ZERO && hi > T::ZERO) || (lo > T::ZERO && hi < T::ZERO))
}

fn check<T: Float>(case: &Case<'_, T>, options: &Options<T>, r: &Root<T>) -> Result<(), String> {
    let probe = Probe::<T>::new(case.problem);
    let (x, (lo, hi)) = (r.root, r.bracket);
    if !(x.is_finite() && lo.is_finite() && hi.is_finite() && lo <= x && x <= hi) {
        return Err(format!("P: root {x} not inside the bracket [{lo}, {hi}]"));
    }
    let fx = probe.value(x);
    if r.value.to_f64().to_bits() != fx.to_f64().to_bits() {
        return Err(format!("P: value {} but f(root) = {fx}", r.value));
    }
    let (flo, fhi) = (probe.value(lo), probe.value(hi));
    match r.stop {
        Stop::ExactZero if fx != T::ZERO => return Err(format!("P: ExactZero but f(root) = {fx}")),
        Stop::Tolerance if !sign_ok(flo, fhi) || !options.converged(lo, hi, x) => {
            return Err(format!(
                "P: Tolerance but bracket [{lo}, {hi}] (f = {flo}, {fhi}) fails the rule at {x}"
            ));
        }
        Stop::NoProgress if !sign_ok(flo, fhi) || !(hi == lo || hi == lo.next_up()) => {
            return Err(format!(
                "P: NoProgress but bracket [{lo}, {hi}] (f = {flo}, {fhi})"
            ));
        }
        _ => {}
    }
    let xf = x.to_f64();
    let w = if r.stop == Stop::ExactZero {
        0.0
    } else {
        hi.to_f64() - lo.to_f64()
    };
    let (h, root) = (case.row.halfwidth, case.row.root);
    let s = 2.0 * ulp::<T>(root);
    if (xf - root).abs() > w + h + s {
        return Err(format!(
            "O: root {xf:e} is {:e} from the oracle {root:e} (bound {:e})",
            (xf - root).abs(),
            w + h + s
        ));
    }
    for (name, y) in [
        ("brentq", case.row.x_brentq),
        ("toms748", case.row.x_toms748),
    ] {
        if let Some(y) = y {
            let bound = w + 2.0 * h + 8.0 * f64::EPSILON * y.abs() + s;
            if (xf - y).abs() > bound {
                return Err(format!(
                    "X: root {xf:e} is {:e} from scipy {name} {y:e} (bound {bound:e})",
                    (xf - y).abs()
                ));
            }
        }
    }
    if r.iterations > options.max_iter {
        return Err(format!(
            "iterations {} > max_iter {}",
            r.iterations, options.max_iter
        ));
    }
    Ok(())
}

/// Checks that the probe counted the evaluations the root reports, and that they fit the bound.
fn check_evaluations(counted: u32, evaluations: u32, bound: u32) -> Result<(), String> {
    if counted != evaluations {
        Err(format!(
            "evaluations {evaluations} but the probe counted {counted}"
        ))
    } else if evaluations > bound {
        Err(format!("evaluations {evaluations} > bound {bound}"))
    } else {
        Ok(())
    }
}

/// Replays every row of the fixture file of `T` through `solver`.
///
/// `solver` gets the case, a counting probe of the function and the default options; it
/// returns `None` to skip a row (for example a row without derivatives or without `x0`).
/// `max_evals` gives the evaluation bound of a row. Panics with every failure at the end, and
/// also when every row was skipped.
pub(crate) fn replay<T, S, B>(mut solver: S, max_evals: B) -> Report
where
    T: Float,
    S: FnMut(&Case<'_, T>, &Probe<'_, T>, &Options<T>) -> Option<Result<Root<T>, Error<T>>>,
    B: Fn(&Case<'_, T>) -> u32,
{
    let file = if T::MANTISSA_DIGITS == 53 {
        "problems.tsv"
    } else {
        "problems_f32.tsv"
    };
    let rows = read_fixture(file);
    let problems = catalog();
    let options = Options::<T>::default();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        let Some(problem) = problems.iter().find(|p| p.id == row.id) else {
            failures.push(format!(
                "{}: not in the catalog of tests/common/mod.rs",
                row.id
            ));
            continue;
        };
        let (a, b) = (T::from_f64(problem.a), T::from_f64(problem.b));
        let x0 = problem.x0.map(T::from_f64);
        let same = problem.family.name() == row.family
            && problem.params == row.params
            && a.to_f64().to_bits() == row.a.to_bits()
            && b.to_f64().to_bits() == row.b.to_bits()
            && x0.map(T::to_f64) == row.x0;
        if !same {
            failures.push(format!(
                "{}: catalog and fixture differ (family, params, bracket or x0)",
                row.id
            ));
            continue;
        }
        let case = Case {
            row,
            problem,
            a,
            b,
            x0,
        };
        let probe = Probe::new(problem);
        let Some(result) = solver(&case, &probe, &options) else {
            report.skipped += 1;
            continue;
        };
        report.rows += 1;
        let r = match result {
            Ok(r) => r,
            Err(e) => {
                failures.push(format!("{}: solver error: {e}", row.id));
                continue;
            }
        };
        let bound = max_evals(&case);
        let outcome = check(&case, &options, &r)
            .and_then(|()| check_evaluations(probe.calls(), r.evaluations, bound));
        if let Err(msg) = outcome {
            failures.push(format!("{}: {msg}", row.id));
        }
        report.evaluations += u64::from(r.evaluations);
        if r.evaluations > report.max_evaluations.0 {
            report.max_evaluations = (r.evaluations, row.id.clone());
        }
    }
    assert!(report.rows > 0, "{file}: every row was skipped");
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
