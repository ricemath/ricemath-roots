//! Emit core catalog results as tab-separated bit patterns for the Node replay.
#![expect(
    trivial_numeric_casts,
    clippy::cast_possible_truncation,
    clippy::panic,
    clippy::print_stdout,
    clippy::map_unwrap_or,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../../tests/common/mod.rs"]
#[expect(
    dead_code,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::expect_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;
use ricemath_roots::{Error, Float, Options, Root, Stop};

fn status<T>(r: &Result<T, Error<impl Float>>) -> i32 {
    match r {
        Ok(_) => 0,
        Err(Error::NoSignChange { .. }) => 1,
        Err(Error::NonFiniteValue { .. }) => 2,
        Err(Error::InvalidInput { .. }) => 3,
        Err(Error::IterationLimit { .. }) => 4,
        Err(e) => panic!("unexpected error: {e}"),
    }
}
macro_rules! precision {
    ($run:ident, $t:ty, $width:literal, [$($solver:ident),+]) => {
        fn $run(index: usize, p: &common::Problem) -> usize {
            let bits = |x: $t| format!(concat!("{:0", $width, "x}"), x.to_bits());
            let output = |method: &str, result: Result<Root<$t>, Error<$t>>| {
                let code = status(&result);
                let fields = match result {
                    Ok(r) => Some((r.root, bits(r.value), r.bracket, r.iterations, r.evaluations,
                        match r.stop {
                            Stop::ExactZero => 1, Stop::Tolerance => 2, Stop::NoProgress => 3,
                            _ => panic!("unexpected stop"),
                        })),
                    Err(Error::IterationLimit { best, bracket, iterations, evaluations }) =>
                        Some((best, "nan".into(), bracket, iterations, evaluations, 0)),
                    Err(_) => None,
                };
                print!("R\t{}\t{index}\t{method}\t{code}\t", stringify!($t));
                if let Some((root, value, (lo, hi), iterations, evaluations, stop)) = fields {
                    println!("{}\t{value}\t{}\t{}\t{iterations}\t{evaluations}\t{stop}",
                        bits(root), bits(lo), bits(hi));
                } else {
                    println!("-\t-\t-\t-\t-\t-\t-");
                }
            };
            let a = <$t>::from_f64(p.a);
            let b = <$t>::from_f64(p.b);
            let f = |x: $t| p.f(f64::from(x)) as $t;
            let options = Options::<$t>::default();
            $(output(stringify!($solver), ricemath_roots::$solver(f, a, b, &options));)+
            let mut count = 7;
            if let Some(x0) = p.x0.filter(|_| p.family.has_derivatives()) {
                let x0 = <$t>::from_f64(x0);
                output("newton", ricemath_roots::newton(|x: $t|
                    (f(x), p.d1(f64::from(x)).unwrap() as $t), a, b, x0, &options));
                output("halley", ricemath_roots::halley(|x: $t|
                    (f(x), p.d1(f64::from(x)).unwrap() as $t, p.d2(f64::from(x)).unwrap() as $t),
                    a, b, x0, &options));
                count += 2;
            }
            let c = <$t>::midpoint(a, b);
            let w = (b - a).abs() / 64.0;
            let result = ricemath_roots::expand_bracket(f, c - w, c + w, 2.0, 60);
            print!("E\t{}\t{index}\t{}\t{}\t{}\t", stringify!($t), bits(c - w), bits(c + w), status(&result));
            if let Ok(r) = result {
                println!("{}\t{}\t{}\t{}\t{}", bits(r.lo), bits(r.hi), bits(r.f_lo), bits(r.f_hi), r.evaluations);
            } else {
                println!("-\t-\t-\t-\t-");
            }
            count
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
fn main() {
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
        println!(
            "P\t{index}\t{}\t{}\t{}\t{}\t{}\t{params}",
            p.id,
            p.family.name(),
            bits(p.a),
            bits(p.b),
            p.x0.map(bits).unwrap_or_else(|| "-".into())
        );
        count += run_f64(index, p) + run_f32(index, p);
    }
    println!("END\t{count}");
}
