# ricemath-roots

One-dimensional root finding in Rust for `f32` and `f64`: bracketing solvers (bisection, Brent, TOMS 748,
Chandrupatla, ITP, Ridders), Newton and Halley with a bracket safeguard, and a helper that expands an interval
until it has a sign change. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, bisection, the test problem catalog, the oracle fixtures and the
gate. The SkyBuild factory writes the other solvers row by row (`PLAN.md`). Nothing is on crates.io; the
crate has `publish = false`.

Every solver is checked on 204 test problems (Alefeld, Potra and Shi 1995; Chandrupatla 1997; as scipy
gives them) against a 60-digit mpmath root, against scipy's `brentq` and `toms748`, and by a property of
the returned bracket.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle dev-001 started 2026-11-29 (standing pull request dev-001 to main).
