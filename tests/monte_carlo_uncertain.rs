//! Monte Carlo check of the `_u` results: a fixed seed, a simulation of the inputs, and the
//! sample standard deviation of the roots against the first-order `std_dev`. A wrong derivative fails it.

use num_core::measured::Measured;
use ricemath_roots::polynomial::{cubic_roots, cubic_roots_u, quadratic_roots, quadratic_roots_u};

/// Fixed-seed generator (xorshift64*), so the run is the same each time.
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let v = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32;
        (f64::from(u32::try_from(v).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.unit(), self.unit());
        (-2.0 * u1.ln()).sqrt() * (core::f64::consts::TAU * u2).cos()
    }
}

fn sample_sd(values: &[f64]) -> f64 {
    let n = f64::from(u32::try_from(values.len()).unwrap());
    let mean = values.iter().sum::<f64>() / n;
    (values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1.0)).sqrt()
}

const N: usize = 20_000;
const SD: f64 = 1e-3;

#[test]
fn monte_carlo_quadratic_roots_u() {
    let x = [1.0, -3.0, 2.0];
    let m = |v| Measured::new(v, SD).unwrap();
    let u = quadratic_roots_u(m(x[0]), m(x[1]), m(x[2])).unwrap();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut runs: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    for _ in 0..N {
        let r = quadratic_roots(
            x[0] + SD * rng.normal(),
            x[1] + SD * rng.normal(),
            x[2] + SD * rng.normal(),
        )
        .unwrap();
        runs[0].push(r.re[0]);
        runs[1].push(r.re[1]);
    }
    for k in 0..2 {
        let mc = sample_sd(&runs[k]);
        let rel = (mc - u.re[k].std_dev).abs() / mc;
        assert!(
            rel < 0.05,
            "root {k}: monte carlo {mc}, first order {}",
            u.re[k].std_dev
        );
    }
}

#[test]
fn monte_carlo_cubic_roots_u() {
    let x = [1.0, 0.0, 0.0, -8.0];
    let m = |v| Measured::new(v, SD).unwrap();
    let u = cubic_roots_u(m(x[0]), m(x[1]), m(x[2]), m(x[3])).unwrap();
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let mut real = Vec::new();
    for _ in 0..N {
        let r = cubic_roots(
            x[0] + SD * rng.normal(),
            x[1] + SD * rng.normal(),
            x[2] + SD * rng.normal(),
            x[3] + SD * rng.normal(),
        )
        .unwrap();
        real.push(r.re[0]);
    }
    let mc = sample_sd(&real);
    let gap = (mc - u.re[0].std_dev).abs() / mc;
    assert!(
        gap < 0.05,
        "monte carlo {mc}, first order {}",
        u.re[0].std_dev
    );
}
