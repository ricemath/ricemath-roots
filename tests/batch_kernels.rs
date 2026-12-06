//! Given identical lanes, dispatched batch solvers must reproduce scalar outcomes.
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
                let values =
                    [r.root, r.value, r.bracket.0, r.bracket.1].map(|x| x.to_f64().to_bits());
                (values, r.iterations, r.evaluations, r.stop)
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
        let mut a = vec![T::ZERO, -T::ZERO, T::MIN_POSITIVE, T::MAX, T::ONE];
        a.extend(
            a.clone()
                .into_iter()
                .flat_map(|x| [x.next_up(), x.next_down(), -x]),
        );
        let b: Vec<_> = a.iter().map(|x| x.next_up()).collect();
        check(&a, &b, |_, x| x);
        check(&a, &vec![T::MAX; a.len()], |_, x| x - T::ONE);
    }
    special::<f64>();
    special::<f32>();
}

// Given no SIMD feature, dispatch remains scalar even on a SIMD-capable CPU.
#[cfg(not(feature = "simd"))]
#[test]
fn dispatch_without_simd_feature_is_scalar() {
    // When the public dispatch name is queried, then it identifies the scalar path.
    assert_eq!(batch_kernel(), "scalar");
}

#[cfg(all(feature = "simd", feature = "std"))]
fn emit_batch_bits<T: Float>() {
    for n in [1, 3, 4, 8, 17, 65] {
        let a = vec![T::ZERO; n];
        let b = vec![T::from_f64(3.0); n];
        for interpolate in [false, true] {
            let mut out = vec![Err(Error::InvalidInput { reason: "unset" }); n];
            let callback = |first: usize, xs: &[T], values: &mut [T]| {
                for (i, (&x, value)) in xs.iter().zip(values).enumerate() {
                    *value = x * x * x
                        - T::from_f64(1.0 + f64::from(u32::try_from(first + i).unwrap()) / 10.0);
                }
            };
            if interpolate {
                chandrupatla_batch(callback, &a, &b, &Options::default(), &mut out).unwrap();
            } else {
                bisect_batch(callback, &a, &b, &Options::default(), &mut out).unwrap();
            }
            for result in out {
                let r = result.unwrap();
                println!(
                    "bits {:?} {} {} {:?}",
                    [r.root, r.value, r.bracket.0, r.bracket.1].map(|x| x.to_f64().to_bits()),
                    r.iterations,
                    r.evaluations,
                    r.stop
                );
            }
        }
    }
}

// Given the SIMD feature, compare both paths in fresh processes so selection is uncached.
#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn simd_and_forced_scalar_results_have_equal_bits() {
    const CHILD: &str = "RICEMATH_ROOTS_BITS_CHILD";
    if std::env::var_os(CHILD).is_some() {
        // Check selection as well as results so the override cannot silently be ignored.
        if std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() == Ok("scalar") {
            assert_eq!(batch_kernel(), "scalar");
        }
        emit_batch_bits::<f32>();
        emit_batch_bits::<f64>();
        return;
    }
    let run = |scalar| {
        let executable = std::env::current_exe().unwrap();
        #[cfg(target_arch = "aarch64")]
        let runner = std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER").ok();
        #[cfg(not(target_arch = "aarch64"))]
        let runner: Option<String> = None;
        let mut child = if let Some(runner) = runner {
            let mut parts = runner.split_whitespace();
            let mut command = std::process::Command::new(parts.next().unwrap());
            command.args(parts).arg(executable);
            command
        } else {
            std::process::Command::new(executable)
        };
        child
            .args([
                "--exact",
                "simd_and_forced_scalar_results_have_equal_bits",
                "--nocapture",
            ])
            .env(CHILD, "1");
        if scalar {
            child.env("RICEMATH_ROOTS_BATCH_KERNEL", "scalar");
        } else {
            child.env_remove("RICEMATH_ROOTS_BATCH_KERNEL");
        }
        let output = child.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("bits "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    // When only the override differs, then every result field has the same bits.
    let scalar = run(true);
    assert_eq!(scalar.len(), 4 * (1 + 3 + 4 + 8 + 17 + 65));
    assert_eq!(scalar, run(false));
}

// Given catalog probes, when replayed as function callbacks, then O, X and P hold.
#[test]
fn catalog_probes_replay_function_values() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            assert_eq!(
                case.x0.is_some(),
                case.row.x0.is_some(),
                "fixture start must be preserved"
            );
            Some(bisect(
                |x| {
                    if case.problem.family.has_derivatives() {
                        probe.d2(x).0
                    } else {
                        probe.f(x)
                    }
                },
                case.a,
                case.b,
                options,
            ))
        },
        common::replay::bisection_bound,
    );
    assert_eq!(report.rows, 204);
}
