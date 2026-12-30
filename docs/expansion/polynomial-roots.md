# Polynomial roots (Rust): signatures, accuracy and what was left out

Module `ricemath_roots::polynomial` (file `src/polynomial.rs`). The functions are generic over `Float` (`f32`, `f64`), allocate nothing and use `libm` through `Float`.

**Order of the coefficients.** `polynomial_roots`, `polynomial_root_errors` and `polynomial_roots_work_len` take the constant term first (ascending powers), the order that `ricemath-cheb` uses for its power coefficients. `quadratic_roots(a, b, c)` and `cubic_roots(a, b, c, d)` take the usual names (`a` is the leading coefficient).

## Signatures

```rust
pub struct Complex<T> { pub re: T, pub im: T }
pub struct SmallRoots<T, const N: usize> { pub re: [T; N], pub im: [T; N] }
pub fn quadratic_roots<T: Float>(a: T, b: T, c: T) -> Result<SmallRoots<T, 2>, Error<T>>
pub fn cubic_roots<T: Float>(a: T, b: T, c: T, d: T) -> Result<SmallRoots<T, 3>, Error<T>>
pub fn polynomial_roots<T: Float>(coefficients: &[T], roots: &mut [Complex<T>], work: &mut [T], options: &Options<T>) -> Result<u32, Error<T>>
pub fn polynomial_root_errors<T: Float>(coefficients: &[T], roots: &[Complex<T>], errors: &mut [T]) -> Result<(), Error<T>>
pub const fn polynomial_roots_work_len(degree: usize) -> usize
```

`polynomial_roots` returns the number of sweeps. `Options::max_iter` is the only option it reads. The limit error is `Error::IterationLimit` with `best` = the largest `|p(z)|` of the roots that did not stop and `bracket` = `(0, 0)`. Invalid input is `Error::InvalidInput`. The new names are in the module only, not at the crate root. No present function changed.

## Method

Aberth-Ehrlich iteration (article "Aberth method" of Wikipedia, read on 2026-12-24, `read: via` this task). Each update uses the newest `z_j` (sequential form of the same equation). Start values: circles with radii from the upper convex hull of `(i, ln |c_i|)`, angle offset 0.7 plus a share of the position, so no start is real and the same input gives the same bits. Roots at 0 are removed first. For `|z| > 1` the reversed polynomial is evaluated at `1 / z`. The stop test for a root is `|p(z)| <= 4 n eps sum |c_i| |z|^i`. Roots are paired into exact conjugates; `im` becomes 0 only when the real point also passes the stop test.

## Measured accuracy (f64, `cargo test --test polynomial -- --ignored --nocapture`)

The oracle is mpmath at 60 digits on the binary64 coefficients (`tools/oracle/gen_polynomial.py`). The generator multiplies the roots back and checks the coefficients. The test tolerance of each root is `16 (4 n eps kappa)^(1/m)` with `kappa = m! sum |c_i| |r|^i / |p^(m)(r)|` for a root of multiplicity `m`.

| Case | Worst relative distance to the oracle root | Digits |
|---|---|---|
| random coefficients, degree 1 to 60 (17 rows) | below 2.6e-14 (most near 2e-16) | 13 to 16 |
| Wilkinson degree 10 | 6.2e-9 | about 8 |
| Wilkinson degree 20 | 5.9e-2 | about 1 (the rounded coefficients make the problem ill-conditioned) |
| roots of 1, degree 100 | 1.1e-16 | 15 to 16 |
| double root | 5.1e-8 | about 7 of 16 (half of the digits) |
| roots 1e-100 to 1e100 (coefficients 1 to 1e150, and times 1e-150) | below 4e-15 | 14 to 15 |

A root of multiplicity 2 has about half of the digits; a root of multiplicity `m` has about `1/m` of the digits.

## Left out, with the reason

- Versions with uncertainties (`_u`, `_propagate`): the crate has none for any present function, and the first-order rule is the distance bound of `polynomial_root_errors`.
- `_f32` names: the functions are generic over `Float`, so `f32` works with the same name.
- Complex coefficients: the task asks for real coefficients (the conjugate pairing needs them).
- Companion matrix method: it needs an eigenvalue solver and work memory of order `n^2`.
- Multiplicity detection and clustering: the stop test accepts a cluster at about `sqrt(eps)`; no cluster report.
- Exports at the crate root and in the other language packages (`capi/`, `go/` and so on): the next tasks do that. The language pages need a line for every root name, so the new names stay in the module until then.

## Languages over the C library (status)

The C library exports `rm_roots_quadratic`, `rm_roots_cubic`, `rm_roots_polynomial`, `rm_roots_polynomial_errors` and `rm_roots_polynomial_work_len` (with `_f32` twins, except the work length). These languages have the functions now: C, C#, Java, Python (ctypes), Perl, Fortran, MATLAB and Octave, R and COBOL. There is no `excel-xll/` folder in this repository, so there is no XLL binding.

## Native ports and the Excel add-in (status)

These languages have the functions now: Go (`go/polynomial.go`, a port of the Rust code), Ada (`Ricemath_Roots.Generic_Polynomial`, a port of the Rust code), JavaScript and WebAssembly (`wasm/`) and the Excel add-in (`excel/`, over the wasm wrapper). Each one covers all five functions and no others. Each test replays the common reference rows of `tests/fixtures_polynomial/` with the tolerance of the Rust test and tests invalid input.
