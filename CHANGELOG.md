# Changelog

## Unreleased

- C library `capi/`: static and shared library, header `capi/include/ricemath_roots.h`, not published.

## 0.1.0

- One-dimensional root finding for `f32` and `f64`: bisection, Brent, TOMS 748,
  Chandrupatla, ITP, Ridders, safeguarded Newton and Halley, and bracket expansion.
- Root-level solver exports, configurable tolerances, typed outcomes and errors.
- Allocation-free `no_std` support with `libm` as the only dependency.
- Independent oracle and SciPy fixture checks, bracket properties, and a
  reproducible validation report with measured closure evaluation counts.
- Usage examples, package include list, and first-release dry-run checklist.
  Publication remains disabled; the owner publishes.
