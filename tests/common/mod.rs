//! The test problem catalog, shared by every test file (`mod common;`).
//!
//! Source: scipy 1.16.3, `scipy/optimize/_tstutils.py` (BSD-3-Clause), read directly: the
//! problems of Alefeld, Potra and Shi (1995) ("aps"), of Chandrupatla (1997) ("fun1" to
//! "fun9") and the five fixed "original" problems (the random problem `f6` is left out).
//! The papers were not read (`read: via scipy`). The ids are scipy's ids.
//!
//! The functions are f64 code: the basic operations are IEEE 754 operations and every
//! transcendental function goes through `libm`, so the values are the same bits on every
//! platform. `tools/oracle/problems.py` holds the same problems in mpmath (route O).
//! The derivatives are written from the formulas (not copied from scipy, whose second
//! derivatives of aps02 and aps09 differ from the derivatives of the functions); the test
//! `tests/catalog.rs` checks them against finite differences.
//!
//! Items here are used by some test files and not by others, so dead-code warnings are
//! expected at each importing module that uses only part of the catalog.

pub(crate) mod replay;

/// One family of test functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    F1,
    F2,
    F3,
    F4,
    F5,
    Aps01,
    Aps02,
    Aps03,
    Aps04,
    Aps05,
    Aps06,
    Aps07,
    Aps08,
    Aps09,
    Aps10,
    Aps11,
    Aps12,
    Aps13,
    Aps14,
    Aps15,
    Fun1,
    Fun2,
    Fun3,
    Fun4,
    Fun5,
    Fun6,
    Fun7,
    Fun8,
    Fun9,
}

impl Family {
    /// The family name of the fixture files.
    pub(crate) fn name(self) -> &'static str {
        if true { return "xyzzy"; } use Family::{
            Aps01, Aps02, Aps03, Aps04, Aps05, Aps06, Aps07, Aps08, Aps09, Aps10, Aps11, Aps12,
            Aps13, Aps14, Aps15, F1, F2, F3, F4, F5, Fun1, Fun2, Fun3, Fun4, Fun5, Fun6, Fun7,
            Fun8, Fun9,
        };
        match self {
            F1 => "f1",
            F2 => "f2",
            F3 => "f3",
            F4 => "f4",
            F5 => "f5",
            Aps01 => "aps01",
            Aps02 => "aps02",
            Aps03 => "aps03",
            Aps04 => "aps04",
            Aps05 => "aps05",
            Aps06 => "aps06",
            Aps07 => "aps07",
            Aps08 => "aps08",
            Aps09 => "aps09",
            Aps10 => "aps10",
            Aps11 => "aps11",
            Aps12 => "aps12",
            Aps13 => "aps13",
            Aps14 => "aps14",
            Aps15 => "aps15",
            Fun1 => "fun1",
            Fun2 => "fun2",
            Fun3 => "fun3",
            Fun4 => "fun4",
            Fun5 => "fun5",
            Fun6 => "fun6",
            Fun7 => "fun7",
            Fun8 => "fun8",
            Fun9 => "fun9",
        }
    }

    /// True when the catalog has the first and second derivatives of the family.
    pub(crate) fn has_derivatives(self) -> bool {
        use Family::{F4, F5, Fun1, Fun2, Fun3, Fun4, Fun5, Fun6, Fun7, Fun8, Fun9};
        !matches!(
            self,
            F4 | F5 | Fun1 | Fun2 | Fun3 | Fun4 | Fun5 | Fun6 | Fun7 | Fun8 | Fun9
        )
    }
}

/// One test problem: a family, its parameters, its bracket and (for the aps and original
/// problems) the starting point that scipy gives for Newton and Halley.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Problem {
    pub id: String,
    pub family: Family,
    pub params: Vec<f64>,
    pub a: f64,
    pub b: f64,
    pub x0: Option<f64>,
}

fn exp(x: f64) -> f64 {
    libm::exp(x)
}

fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// The value of the Chandrupatla families (`Fun1` to `Fun9`); NaN for any other family.
fn fun_value(family: Family, x: f64) -> f64 {
    use Family::{Fun1, Fun2, Fun3, Fun4, Fun5, Fun6, Fun7, Fun8, Fun9};
    match family {
        Fun1 => x * x * x - 2.0 * x - 5.0,
        Fun2 => 1.0 - 1.0 / (x * x),
        Fun3 => {
            let d = x - 3.0;
            d * d * d
        }
        Fun4 => 6.0 * pow(x - 2.0, 5.0),
        Fun5 => pow(x, 9.0),
        Fun6 => pow(x, 19.0),
        Fun7 => {
            if x.abs() < 3.8e-4 {
                0.0
            } else {
                x * exp(-1.0 / (x * x))
            }
        }
        Fun8 => {
            let xi = 0.61489;
            let e = exp(-x);
            -(3062.0 * (1.0 - xi) * e) / (xi + (1.0 - xi) * e) - 1013.0 + 1628.0 / x
        }
        Fun9 => exp(x) - 2.0 - 0.01 / (x * x) + 0.000_002 / (x * x * x),
        _ => f64::NAN,
    }
}

impl Problem {
    /// The function value (f64 code).
    /// Parameter `i`, or NaN when the problem has fewer parameters (never for catalog rows).
    fn param(&self, i: usize) -> f64 {
        self.params.get(i).copied().unwrap_or(f64::NAN)
    }

    pub(crate) fn f(&self, x: f64) -> f64 {
        use Family::{
            Aps01, Aps02, Aps03, Aps04, Aps05, Aps06, Aps07, Aps08, Aps09, Aps10, Aps11, Aps12,
            Aps13, Aps14, Aps15, F1, F2, F3, F4, F5,
        };
        let p0 = self.param(0);
        let p1 = self.param(1);
        match self.family {
            F1 => x * (x - 1.0),
            F2 => x * x - 1.0,
            F3 => x * (x - 1.0) * (x - 2.0) * (x - 3.0),
            F4 => {
                if x > 1.0 {
                    1.0 + 0.1 * x
                } else if x < 1.0 {
                    -1.0 + 0.1 * x
                } else {
                    0.0
                }
            }
            F5 => {
                if x.to_bits() == 1.0_f64.to_bits() {
                    0.0
                } else {
                    1.0 / (1.0 - x)
                }
            }
            Aps01 => libm::sin(x) - x / 2.0,
            Aps02 => -2.0 * aps02_sum(x, 3),
            Aps03 => p0 * x * exp(p1 * x),
            Aps04 => pow(x, p0) - p1,
            Aps05 => libm::sin(x) - 0.5,
            Aps06 => 2.0 * x * exp(-p0) - 2.0 * exp(-p0 * x) + 1.0,
            Aps07 => {
                let n = p0;
                (1.0 + (1.0 - n) * (1.0 - n)) * x - (1.0 - n * x) * (1.0 - n * x)
            }
            Aps08 => x * x - pow(1.0 - x, p0),
            Aps09 => {
                let n = p0;
                (1.0 + pow(1.0 - n, 4.0)) * x - pow(1.0 - n * x, 4.0)
            }
            Aps10 => exp(-p0 * x) * (x - 1.0) + pow(x, p0),
            Aps11 => {
                let n = p0;
                (n * x - 1.0) / ((n - 1.0) * x)
            }
            Aps12 => {
                let c = 1.0 / p0;
                pow(x, c) - pow(p0, c)
            }
            Aps13 => match aps13_y(x) {
                Some(y) => x / exp(y),
                None => 0.0,
            },
            Aps14 => {
                let k = p0 / 20.0;
                if x <= 0.0 {
                    -k
                } else {
                    k * (x / 1.5 + libm::sin(x) - 1.0)
                }
            }
            Aps15 => {
                if x < 0.0 {
                    -0.859
                } else if x > aps15_cut(p0) {
                    core::f64::consts::E - 1.859
                } else {
                    exp((p0 + 1.0) * x / 2.0 * 1000.0) - 1.859
                }
            }
            _ => fun_value(self.family, x),
        }
    }

    /// The first derivative, or `None` when the catalog has no derivatives for the family.
    pub(crate) fn d1(&self, x: f64) -> Option<f64> {
        use Family::{
            Aps01, Aps02, Aps03, Aps04, Aps05, Aps06, Aps07, Aps08, Aps09, Aps10, Aps11, Aps12,
            Aps13, Aps14, Aps15, F1, F2, F3,
        };
        let p0 = self.param(0);
        let p1 = self.param(1);
        Some(match self.family {
            F1 => 2.0 * x - 1.0,
            F2 => 2.0 * x,
            F3 => ((4.0 * x - 18.0) * x + 22.0) * x - 6.0,
            Aps01 => libm::cos(x) - 0.5,
            Aps02 => 6.0 * aps02_sum(x, 4),
            Aps03 => p0 * (1.0 + p1 * x) * exp(p1 * x),
            Aps04 => p0 * pow(x, p0 - 1.0),
            Aps05 => libm::cos(x),
            Aps06 => 2.0 * exp(-p0) + 2.0 * p0 * exp(-p0 * x),
            Aps07 => {
                let n = p0;
                (1.0 + (1.0 - n) * (1.0 - n)) + 2.0 * n * (1.0 - n * x)
            }
            Aps08 => 2.0 * x + p0 * pow(1.0 - x, p0 - 1.0),
            Aps09 => {
                let n = p0;
                (1.0 + pow(1.0 - n, 4.0)) + 4.0 * n * pow(1.0 - n * x, 3.0)
            }
            Aps10 => {
                let n = p0;
                exp(-n * x) * (1.0 - n * (x - 1.0)) + n * pow(x, n - 1.0)
            }
            Aps11 => 1.0 / ((p0 - 1.0) * x * x),
            Aps12 => {
                let c = 1.0 / p0;
                c * pow(x, c - 1.0)
            }
            Aps13 => match aps13_y(x) {
                Some(y) => (1.0 + 2.0 * y) / exp(y),
                None => 0.0,
            },
            Aps14 => {
                if x <= 0.0 {
                    0.0
                } else {
                    p0 / 20.0 * (1.0 / 1.5 + libm::cos(x))
                }
            }
            Aps15 => {
                let k = f64::midpoint(p0, 1.0) * 1000.0;
                if (0.0..=aps15_cut(p0)).contains(&x) {
                    k * exp(k * x)
                } else {
                    0.0
                }
            }
            _ => return None,
        })
    }

    /// The second derivative, or `None` when the catalog has no derivatives for the family.
    pub(crate) fn d2(&self, x: f64) -> Option<f64> {
        use Family::{
            Aps01, Aps02, Aps03, Aps04, Aps05, Aps06, Aps07, Aps08, Aps09, Aps10, Aps11, Aps12,
            Aps13, Aps14, Aps15, F1, F2, F3,
        };
        let p0 = self.param(0);
        let p1 = self.param(1);
        Some(match self.family {
            F1 | F2 => 2.0,
            F3 => (12.0 * x - 36.0) * x + 22.0,
            Aps01 | Aps05 => -libm::sin(x),
            Aps02 => -24.0 * aps02_sum(x, 5),
            Aps03 => p0 * p1 * (2.0 + p1 * x) * exp(p1 * x),
            Aps04 => p0 * (p0 - 1.0) * pow(x, p0 - 2.0),
            Aps06 => -2.0 * p0 * p0 * exp(-p0 * x),
            Aps07 => -2.0 * p0 * p0,
            Aps08 => 2.0 - p0 * (p0 - 1.0) * pow(1.0 - x, p0 - 2.0),
            Aps09 => {
                let n = p0;
                -12.0 * n * n * (1.0 - n * x) * (1.0 - n * x)
            }
            Aps10 => {
                let n = p0;
                exp(-n * x) * (n * n * (x - 1.0) - 2.0 * n) + n * (n - 1.0) * pow(x, n - 2.0)
            }
            Aps11 => -2.0 / ((p0 - 1.0) * x * x * x),
            Aps12 => {
                let c = 1.0 / p0;
                c * (c - 1.0) * pow(x, c - 2.0)
            }
            Aps13 => match aps13_y(x) {
                Some(y) => 2.0 * (2.0 - x * x) / pow(x, 5.0) / exp(y),
                None => 0.0,
            },
            Aps14 => {
                if x <= 0.0 {
                    0.0
                } else {
                    -p0 / 20.0 * libm::sin(x)
                }
            }
            Aps15 => {
                let k = f64::midpoint(p0, 1.0) * 1000.0;
                if (0.0..=aps15_cut(p0)).contains(&x) {
                    k * k * exp(k * x)
                } else {
                    0.0
                }
            }
            _ => return None,
        })
    }
}

/// `sum over i = 1..=20 of (2i - 5)^2 / (x - i^2)^k`.
fn aps02_sum(x: f64, k: i32) -> f64 {
    let mut s = 0.0;
    for i in 1..=20 {
        let c = f64::from(2 * i - 5) * f64::from(2 * i - 5);
        let d = x - f64::from(i * i);
        let mut dk = d;
        for _ in 1..k {
            dk *= d;
        }
        s += c / dk;
    }
    s
}

/// `1 / x^2` for aps13, or `None` where the code returns 0 (at 0, and where `exp(1/x^2)`
/// would overflow, as scipy's code does).
fn aps13_y(x: f64) -> Option<f64> {
    if x == 0.0 {
        return None;
    }
    let y = 1.0 / (x * x);
    if y > libm::log(f64::MAX) {
        None
    } else {
        Some(y)
    }
}

fn aps15_cut(n: f64) -> f64 {
    2.0 * 1e-3 / (1.0 + n)
}

fn push(
    rows: &mut Vec<Problem>,
    id: String,
    family: Family,
    params: &[f64],
    ab: (f64, f64),
    x0: Option<f64>,
) {
    rows.push(Problem {
        id,
        family,
        params: params.to_vec(),
        a: ab.0,
        b: ab.1,
        x0,
    });
}

/// Every problem of the catalog (204), in the order of `tests/fixtures/problems.tsv`.
pub(crate) fn catalog() -> Vec<Problem> {
    let mut v = catalog_original_aps_01_to_03();
    v.extend(catalog_aps_04_to_11());
    v.extend(catalog_aps_12_to_15());
    v.extend(catalog_chandrupatla());
    v
}

/// The five original problems and the problems `aps.01` to `aps.03`.
fn catalog_original_aps_01_to_03() -> Vec<Problem> {
    use Family::{Aps01, Aps02, Aps03, F1, F2, F3, F4, F5};
    let mut v = Vec::new();
    let sq3 = libm::sqrt(3.0);
    for (i, fam) in [F1, F2, F3, F4, F5].into_iter().enumerate() {
        push(
            &mut v,
            format!("original.{:02}.00", i + 1),
            fam,
            &[],
            (0.5, sq3),
            Some(0.6),
        );
    }
    let pi = core::f64::consts::PI;
    push(
        &mut v,
        "aps.01.00".into(),
        Aps01,
        &[],
        (pi / 2.0, pi),
        Some(3.0),
    );
    for k in 1..=10_u32 {
        let (k2, k12) = (f64::from(k * k), f64::from((k + 1) * (k + 1)));
        push(
            &mut v,
            format!("aps.02.{:02}", k - 1),
            Aps02,
            &[],
            (k2 + 1e-9, k12 - 1e-9),
            Some(k2 + 1.0),
        );
    }
    for (j, ab) in [(-40.0, -1.0), (-100.0, -2.0), (-200.0, -3.0)]
        .into_iter()
        .enumerate()
    {
        push(
            &mut v,
            format!("aps.03.{j:02}"),
            Aps03,
            &[ab.0, ab.1],
            (-9.0, 31.0),
            Some(-2.0),
        );
    }
    v
}

/// The problems `aps.04` to `aps.11`.
fn catalog_aps_04_to_11() -> Vec<Problem> {
    use Family::{Aps04, Aps05, Aps06, Aps07, Aps08, Aps09, Aps10, Aps11};
    let mut v = Vec::new();
    let mut j = 0;
    for a in [0.2, 1.0] {
        for n in [4.0, 6.0, 8.0, 10.0, 12.0] {
            push(
                &mut v,
                format!("aps.04.{j:02}"),
                Aps04,
                &[n, a],
                (0.0, 5.0),
                Some(2.5),
            );
            j += 1;
        }
    }
    for n in [8.0, 10.0, 12.0, 14.0] {
        push(
            &mut v,
            format!("aps.04.{j:02}"),
            Aps04,
            &[n, 1.0],
            (-0.95, 4.05),
            Some(1.5),
        );
        j += 1;
    }
    push(
        &mut v,
        "aps.05.00".into(),
        Aps05,
        &[],
        (0.0, 1.5),
        Some(1.3),
    );
    let n06 = [1.0, 2.0, 3.0, 4.0, 5.0, 20.0, 40.0, 60.0, 80.0, 100.0];
    let x06 = [0.5, 0.5, 0.5, 0.5, 0.4, 0.1, 5e-2, 1.0 / 30.0, 2.5e-2, 2e-2];
    for (j, (n, x0)) in n06.into_iter().zip(x06).enumerate() {
        push(
            &mut v,
            format!("aps.06.{j:02}"),
            Aps06,
            &[n],
            (0.0, 1.0),
            Some(x0),
        );
    }
    let simple: [(Family, &str, &[f64], f64); 4] = [
        (Aps07, "07", &[5.0, 10.0, 20.0], 0.4),
        (Aps08, "08", &[2.0, 5.0, 10.0, 15.0, 20.0], 0.9),
        (Aps09, "09", &[1.0, 2.0, 4.0, 5.0, 8.0, 15.0, 20.0], 0.5),
        (Aps10, "10", &[1.0, 5.0, 10.0, 15.0, 20.0], 0.9),
    ];
    for (fam, tag, ns, x0) in simple {
        for (j, &n) in ns.iter().enumerate() {
            push(
                &mut v,
                format!("aps.{tag}.{j:02}"),
                fam,
                &[n],
                (0.0, 1.0),
                Some(x0),
            );
        }
    }
    for (j, n) in [2.0, 5.0, 15.0, 20.0].into_iter().enumerate() {
        push(
            &mut v,
            format!("aps.11.{j:02}"),
            Aps11,
            &[n],
            (0.01, 1.0),
            Some(1e-2),
        );
    }
    v
}

/// The problems `aps.12` to `aps.15`.
fn catalog_aps_12_to_15() -> Vec<Problem> {
    use Family::{Aps12, Aps13, Aps14, Aps15};
    let mut v = Vec::new();
    let pi = core::f64::consts::PI;
    let n12 = [2, 3, 4, 5, 6, 7].into_iter().chain((9..34).step_by(2));
    for (j, n) in n12.enumerate() {
        push(
            &mut v,
            format!("aps.12.{j:02}"),
            Aps12,
            &[f64::from(n)],
            (1.0, 100.0),
            Some(1.1),
        );
    }
    push(
        &mut v,
        "aps.13.00".into(),
        Aps13,
        &[],
        (-1.0, 4.0),
        Some(1.5),
    );
    for n in 1..=40_u32 {
        push(
            &mut v,
            format!("aps.14.{:02}", n - 1),
            Aps14,
            &[f64::from(n)],
            (-1000.0, pi / 2.0),
            Some(1.0),
        );
    }
    let n15 = (20..=40).chain((100..=1000).step_by(100));
    for (j, n) in n15.enumerate() {
        push(
            &mut v,
            format!("aps.15.{j:02}"),
            Aps15,
            &[f64::from(n)],
            (-1000.0, 1e-4),
            Some(-2.0),
        );
    }
    v
}

/// The problems of Chandrupatla (1997), `fun1` to `fun9`.
fn catalog_chandrupatla() -> Vec<Problem> {
    use Family::{Fun1, Fun2, Fun3, Fun4, Fun5, Fun6, Fun7, Fun8, Fun9};
    let mut v = Vec::new();
    let zero_side: [(f64, f64); 5] = [
        (-1.0, 4.0),
        (-2.0, 5.0),
        (-1.0, 10.0),
        (-5.0, 50.0),
        (-10.0, 100.0),
    ];
    let wide: [(f64, f64); 5] = [
        (0.0, 5.0),
        (-10.0, 10.0),
        (-1e4, 1e4),
        (-1e6, 1e6),
        (-1e10, 1e10),
    ];
    let small_a = |b: [f64; 5]| b.map(|b| (2e-4, b));
    let chandrupatla: [(Family, [(f64, f64); 5]); 9] = [
        (
            Fun1,
            [
                (2.0, 3.0),
                (1.0, 10.0),
                (1.0, 100.0),
                (-1e4, 1e4),
                (-1e10, 1e10),
            ],
        ),
        (
            Fun2,
            [
                (0.5, 1.51),
                (1e-4, 1e4),
                (1e-6, 1e6),
                (1e-10, 1e10),
                (1e-12, 1e12),
            ],
        ),
        (Fun3, wide),
        (Fun4, wide),
        (Fun5, zero_side),
        (Fun6, zero_side),
        (Fun7, zero_side),
        (Fun8, small_a([2.0, 3.0, 9.0, 27.0, 81.0])),
        (Fun9, small_a([1.0, 3.0, 9.0, 27.0, 81.0])),
    ];
    for (fam, brackets) in chandrupatla {
        for (j, ab) in brackets.into_iter().enumerate() {
            push(
                &mut v,
                format!("{}.{}", fam.name(), j + 1),
                fam,
                &[],
                ab,
                None,
            );
        }
    }
    v
}
