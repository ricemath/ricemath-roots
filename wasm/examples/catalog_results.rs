//! Emit core catalog results as tab-separated bit patterns for the Node replay.
#[path = "../../tests/common/mod.rs"]
mod common;

// The shared catalog and replay helpers serve every test file. Naming the items that this
// file does not call keeps them in use here without a lint suppression.
const _: () = {
    use common::replay::{Case, Probe, bisection_bound, replay};
    use ricemath_roots::{Error, Options, Root};
    type Outcome = Option<Result<Root<f64>, Error<f64>>>;
    type Solver = fn(&Case<'_, f64>, &Probe<'_, f64>, &Options<f64>) -> Outcome;
    let _ = replay::<f64, Solver, fn(&Case<'_, f64>) -> u32>;
    let _ = bisection_bound::<f64>;
    let _ = Probe::<f64>::f;
    let _ = Probe::<f64>::d1;
    let _ = Probe::<f64>::d2;
    let _ = |case: &Case<'_, f64>| case.x0;
};

use ricemath_roots::{Error, Float, Options, Root, Scalar, Stop};
use std::io::{self, Write};

fn status<T>(r: &Result<T, Error<impl Float>>) -> i32 {
    match r {
        Ok(_) => 0,
        Err(Error::NoSignChange { .. }) => 1,
        Err(Error::NonFiniteValue { .. }) => 2,
        Err(Error::InvalidInput { .. }) => 3,
        Err(Error::IterationLimit { .. }) => 4,
        Err(_) => -1,
    }
}
macro_rules! precision {
    ($run:ident, $t:ty, $width:literal, [$($solver:ident),+]) => {
        fn $run(index: usize, p: &common::Problem, out: &mut impl Write) -> io::Result<usize> {
            let bits = |x: $t| format!(concat!("{:0", $width, "x}"), x.to_bits());
            let mut output = |method: &str, result: Result<Root<$t>, Error<$t>>| -> io::Result<()> {
                let code = status(&result);
                let fields = match result {
                    Ok(r) => Some((r.root, bits(r.value), r.bracket, r.iterations, r.evaluations,
                        match r.stop {
                            Stop::ExactZero => 1, Stop::Tolerance => 2, Stop::NoProgress => 3,
                            _ => -1,
                        })),
                    Err(Error::IterationLimit { best, bracket, iterations, evaluations }) =>
                        Some((best, "nan".into(), bracket, iterations, evaluations, 0)),
                    Err(_) => None,
                };
                write!(out, "R\t{}\t{index}\t{method}\t{code}\t", stringify!($t))?;
                if let Some((root, value, (lo, hi), iterations, evaluations, stop)) = fields {
                    writeln!(out, "{}\t{value}\t{}\t{}\t{iterations}\t{evaluations}\t{stop}",
                        bits(root), bits(lo), bits(hi))
                } else {
                    writeln!(out, "-\t-\t-\t-\t-\t-\t-")
                }
            };
            let a = <$t>::from_f64(p.a);
            let b = <$t>::from_f64(p.b);
            let f = |x: $t| <$t>::from_f64(p.f(f64::from(x)));
            let options = Options::<$t>::default();
            $(output(stringify!($solver), ricemath_roots::$solver(f, a, b, &options))?;)+
            let mut count = 7;
            if let Some(x0) = p.x0.filter(|_| p.family.has_derivatives()) {
                let x0 = <$t>::from_f64(x0);
                output("newton", ricemath_roots::newton(|x: $t|
                    (f(x), <$t>::from_f64(p.d1(f64::from(x)).unwrap_or(f64::NAN))), a, b, x0, &options))?;
                output("halley", ricemath_roots::halley(|x: $t|
                    (f(x), <$t>::from_f64(p.d1(f64::from(x)).unwrap_or(f64::NAN)), <$t>::from_f64(p.d2(f64::from(x)).unwrap_or(f64::NAN))),
                    a, b, x0, &options))?;
                count += 2;
            }
            let c = <$t>::midpoint(a, b);
            let w = (b - a).abs() / 64.0;
            let result = ricemath_roots::expand_bracket(f, c - w, c + w, 2.0, 60);
            write!(out, "E\t{}\t{index}\t{}\t{}\t{}\t", stringify!($t), bits(c - w), bits(c + w), status(&result))?;
            if let Ok(r) = result {
                writeln!(out, "{}\t{}\t{}\t{}\t{}", bits(r.lo), bits(r.hi), bits(r.f_lo), bits(r.f_hi), r.evaluations)?;
            } else {
                writeln!(out, "-\t-\t-\t-\t-")?;
            }
            Ok(count)
        }
    };
}
precision!(
    run_f64,
    f64,
    "16",
    [bisect, brent, toms748, chandrupatla, itp, ridders]
);
precision!(
    run_f32,
    f32,
    "8",
    [bisect, brent, toms748, chandrupatla, itp, ridders]
);
fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut count = 0;
    for (index, p) in common::catalog().iter().enumerate() {
        let bits = |x: f64| format!("{:016x}", x.to_bits());
        let params = if p.params.is_empty() {
            "-".into()
        } else {
            p.params
                .iter()
                .copied()
                .map(bits)
                .collect::<Vec<_>>()
                .join(",")
        };
        writeln!(
            out,
            "P\t{index}\t{}\t{}\t{}\t{}\t{}\t{params}",
            p.id,
            p.family.name(),
            bits(p.a),
            bits(p.b),
            p.x0.map_or_else(|| "-".into(), bits)
        )?;
        count += run_f64(index, p, &mut out)? + run_f32(index, p, &mut out)?;
    }
    writeln!(out, "END\t{count}")
}
