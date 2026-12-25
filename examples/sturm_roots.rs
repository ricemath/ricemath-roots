//! Count and find the real roots of `x^3 - 3x + 1` with exact integer arithmetic.
use ricemath_roots::sturm::{RefinedRoot, count_real_roots, real_roots};

fn main() {
    let c = [1i64, -3, 0, 1];
    let n = count_real_roots(&c).unwrap();
    let mut roots = [RefinedRoot {
        root: 0.0,
        width: 0.0,
    }; 3];
    real_roots(&c, &mut roots).unwrap();
    println!("{n} real roots: {:?}", roots.map(|r| r.root));
}
