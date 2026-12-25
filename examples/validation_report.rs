//! Replay the committed fixtures and write deterministic JSON to the first argument.
//! O and X report absolute root errors and the matching replay bounds. P reports bracket
//! width against the stopping bound (zero/value for `ExactZero`, one float gap for
//! `NoProgress`). The replay helper also asserts every other P invariant and evaluation bound.

#[path = "../tests/common/mod.rs"]
mod common;

use std::io::{self, Write};

#[path = "validation_report/functions.rs"]
mod functions;

use common::replay::{Case, Probe, bisection_bound, replay};
use ricemath_roots::{
    Error, Float, Options, Root, Stop, bisect, brent, chandrupatla, expand_bracket, halley, itp,
    newton, ridders, toms748,
};

const SOLVERS: [&str; 9] = [
    "bisect",
    "brent",
    "toms748",
    "chandrupatla",
    "itp",
    "ridders",
    "newton",
    "halley",
    "expand_bracket+bisect",
];
const MAX_STEPS: u32 = 60;

#[derive(Default)]
struct Maximum {
    row: String,
    error: f64,
    tolerance: f64,
}

impl Maximum {
    fn record(&mut self, row: &str, error: f64, tolerance: f64) {
        assert!(error.is_finite() && tolerance.is_finite());
        assert!(error <= tolerance, "{row}: {error:e} > {tolerance:e}");
        if self.row.is_empty() || error > self.error {
            row.clone_into(&mut self.row);
            self.error = error;
            self.tolerance = tolerance;
        }
    }

    fn write(&self, out: &mut impl Write) -> io::Result<()> {
        write!(
            out,
            "{{\"row\":{:?},\"error\":{:.17e},\"tolerance\":{:.17e}}}",
            self.row, self.error, self.tolerance
        )
    }
}

#[derive(Default)]
struct Routes {
    o: Maximum,
    x_brentq: Maximum,
    x_toms748: Maximum,
    p: Maximum,
}

impl Routes {
    fn record<T: Float>(&mut self, case: &Case<'_, T>, options: &Options<T>, r: &Root<T>) {
        let row = case.row;
        let x = r.root.to_f64();
        let (lo, hi) = r.bracket;
        let width = if r.stop == Stop::ExactZero {
            0.0
        } else {
            hi.to_f64() - lo.to_f64()
        };
        // Keep these formulas identical to the documented bounds in common::replay.
        let ulp = (row.root.abs() * T::EPSILON.to_f64())
            .max(T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64());
        let slack = 2.0 * ulp;
        self.o
            .record(&row.id, (x - row.root).abs(), width + row.halfwidth + slack);
        for (maximum, reference) in [
            (&mut self.x_brentq, row.x_brentq),
            (&mut self.x_toms748, row.x_toms748),
        ] {
            if let Some(y) = reference {
                maximum.record(
                    &row.id,
                    (x - y).abs(),
                    width + 2.0 * row.halfwidth + 8.0 * f64::EPSILON * y.abs() + slack,
                );
            }
        }
        let (error, tolerance) = match r.stop {
            Stop::ExactZero => (r.value.to_f64().abs(), 0.0),
            Stop::Tolerance => ((hi - lo).to_f64().abs(), options.tolerance(r.root).to_f64()),
            Stop::NoProgress => (width, lo.next_up().to_f64() - lo.to_f64()),
            // An unknown stopping rule gives NaN, and `record` rejects it with its finite check.
            _ => (f64::NAN, 0.0),
        };
        self.p.record(&row.id, error, tolerance);
    }
}

// Use the same interior seed and exclusions as tests/bracket.rs: the seed must need
// expansion and leave space on both sides of the oracle root within the fixture bracket.
fn expanded<T: Float>(
    case: &Case<'_, T>,
    probe: &Probe<'_, T>,
    options: &Options<T>,
) -> Option<Result<Root<T>, Error<T>>> {
    let root = T::from_f64(case.row.root);
    let left = root - case.a;
    let right = case.b - root;
    let d = left.min(right);
    if !d.is_finite() || d <= T::ZERO {
        return None;
    }
    let offset = d / T::from_u32(4);
    let c = if left < right {
        root + offset
    } else {
        root - offset
    };
    let halfwidth = d / T::from_u32(64);
    let (a, b) = (c - halfwidth, c + halfwidth);
    if a == b {
        return None;
    }
    let value = |x: T| T::from_f64(case.problem.f(x.to_f64()));
    let (fa, fb) = (value(a), value(b));
    if fa == T::ZERO
        || fb == T::ZERO
        || ((fa < T::ZERO && fb > T::ZERO) || (fa > T::ZERO && fb < T::ZERO))
        || (a.to_f64() <= case.row.root && case.row.root <= b.to_f64())
    {
        return None;
    }
    Some(
        expand_bracket(|x| probe.f(x), a, b, T::TWO, MAX_STEPS).and_then(|bracket| {
            assert!(bracket.lo >= case.a && bracket.hi <= case.b);
            assert!(bracket.evaluations <= 2 + 2 * MAX_STEPS);
            bisect(|x| probe.f(x), bracket.lo, bracket.hi, options).map(|mut r| {
                r.evaluations += bracket.evaluations;
                r
            })
        }),
    )
}

fn solve<T: Float>(
    solver: &str,
    case: &Case<'_, T>,
    probe: &Probe<'_, T>,
    options: &Options<T>,
) -> Option<Result<Root<T>, Error<T>>> {
    let f = |x| probe.f(x);
    Some(match solver {
        "bisect" => bisect(f, case.a, case.b, options),
        "brent" => brent(f, case.a, case.b, options),
        "toms748" => toms748(f, case.a, case.b, options),
        "chandrupatla" => chandrupatla(f, case.a, case.b, options),
        "itp" => itp(f, case.a, case.b, options),
        "ridders" => ridders(f, case.a, case.b, options),
        "newton" | "halley" => {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            let x0 = case.x0?;
            if solver == "newton" {
                newton(|x| probe.d1(x), case.a, case.b, x0, options)
            } else {
                halley(|x| probe.d2(x), case.a, case.b, x0, options)
            }
        }
        "expand_bracket+bisect" => return expanded(case, probe, options),
        // An unknown solver name skips the row; the report counts skipped rows.
        _ => return None,
    })
}

fn entry<T: Float>(out: &mut impl Write, solver: &str, last: bool) -> io::Result<()> {
    let mut routes = Routes::default();
    let report = replay::<T, _, _>(
        |case, probe, options| {
            let result = solve(solver, case, probe, options)?;
            if let Ok(ref r) = result {
                routes.record(case, options, r);
            }
            Some(result)
        },
        |case| {
            let b = bisection_bound(case);
            match solver {
                "bisect" => b,
                "itp" => b + 1,
                "ridders" => 2 * b,
                "newton" | "halley" => 2 * b + 1,
                "expand_bracket+bisect" => 2 + 2 * MAX_STEPS + b,
                _ => 3 * b,
            }
        },
    );
    write!(
        out,
        "{{\"solver\":{solver:?},\"type\":{:?},\"rows\":{},\"skipped\":{},\"evaluations\":{},\"O\":",
        core::any::type_name::<T>(),
        report.rows,
        report.skipped,
        report.evaluations
    )?;
    routes.o.write(out)?;
    write!(out, ",\"X_brentq\":")?;
    routes.x_brentq.write(out)?;
    write!(out, ",\"X_toms748\":")?;
    routes.x_toms748.write(out)?;
    write!(out, ",\"P\":")?;
    routes.p.write(out)?;
    writeln!(out, "}}{}", if last { "" } else { "," })
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report OUTPUT.json")?;
    let mut output = Vec::new();
    writeln!(output, "[")?;
    // The entries of the functions come first, so no old line of the report changes.
    functions::entries(&mut output)?;
    for (index, solver) in SOLVERS.iter().enumerate() {
        entry::<f64>(&mut output, solver, false)?;
        entry::<f32>(&mut output, solver, index + 1 == SOLVERS.len())?;
    }
    writeln!(output, "]")?;
    std::fs::write(path, output)?;
    Ok(())
}
