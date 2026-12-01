//! Given identical lanes, dispatched batch solvers must reproduce scalar outcomes.
#[expect(
    dead_code,
    reason = "the shared catalog also supports derivative and fixture tests"
)]
mod common;
use ricemath_roots::batch::{batch_kernel, bisect_batch, chandrupatla_batch};
use ricemath_roots::{Error, Float, Options, Root, bisect, chandrupatla};

fn check<T: Float>(a: &[T], b: &[T], f: impl Fn(usize, T) -> T) {
    let options = Options::default();
    for interpolate in [false, true] {
        let mut out = vec![Err(Error::InvalidInput { reason: "unset" }); a.len()];
        let callback = |first: usize, xs: &[T], values: &mut [T]| {
            for (i, (x, v)) in xs.iter().zip(values).enumerate() {
                *v = f(first + i, *x);
            }
        };
        if interpolate {
            chandrupatla_batch(callback, a, b, &options, &mut out).unwrap();
        } else {
            bisect_batch(callback, a, b, &options, &mut out).unwrap();
        }
        for (i, ((&a, &b), got)) in a.iter().zip(b).zip(out).enumerate() {
            let scalar = if interpolate {
                chandrupatla(|x| f(i, x), a, b, &options)
            } else {
                bisect(|x| f(i, x), a, b, &options)
            };
            let bits = |r: Root<T>| {
                (
                    r.root.to_f64().to_bits(),
                    r.value.to_f64().to_bits(),
                    r.bracket.0.to_f64().to_bits(),
                    r.bracket.1.to_f64().to_bits(),
                    r.iterations,
                    r.evaluations,
                    r.stop,
                )
            };
            match (got, scalar) {
                (Ok(got), Ok(want)) => assert_eq!(bits(got), bits(want), "lane {i}"),
                (got, want) => assert_eq!(format!("{got:?}"), format!("{want:?}"), "lane {i}"),
            }
        }
    }
}
#[test]
fn dispatch_matches_scalar_solvers() {
    eprintln!("{}", batch_kernel());
    let problems = common::catalog();
    let a: Vec<_> = problems.iter().map(|p| p.a).collect();
    let b: Vec<_> = problems.iter().map(|p| p.b).collect();
    check(&a, &b, |i, x| problems[i].f(x));
    let a: Vec<_> = a.iter().map(|x| <f32 as Float>::from_f64(*x)).collect();
    let b: Vec<_> = b.iter().map(|x| <f32 as Float>::from_f64(*x)).collect();
    check(&a, &b, |i, x| {
        <f32 as Float>::from_f64(problems[i].f(f64::from(x)))
    });
}
#[test]
fn odd_lane_counts() {
    for n in 1..=17 {
        check(&vec![0.0_f64; n], &vec![2.0; n], |_, x| x * x - 2.0);
        check(&vec![0.0_f32; n], &vec![2.0; n], |_, x| x * x - 2.0);
    }
}
#[test]
fn special_values() {
    fn special<T: Float>() {
        let values = [
            T::ZERO,
            -T::ZERO,
            T::ZERO.next_up(),
            T::ZERO.next_down(),
            T::MIN_POSITIVE,
            T::MAX,
            T::MAX.next_down(),
            T::ONE,
            T::ONE.next_up(),
            T::ONE.next_down(),
        ];
        let a: Vec<_> = values
            .iter()
            .copied()
            .chain(values.iter().map(|x| -*x))
            .collect();
        let b: Vec<_> = a.iter().map(|x| x.next_up()).collect();
        check(&a, &b, |_, x| x);
        check(&a, &vec![T::MAX; a.len()], |_, x| x - T::ONE);
    }
    special::<f64>();
    special::<f32>();
}
