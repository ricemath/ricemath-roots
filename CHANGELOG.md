# Changelog

## Unreleased

- Repository seeded from the ricemath-psychro template (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Options`, `Root`, `Stop`, `Bracket`, `Error`.
- `bisect`, with unit tests and the replay of every fixture row (f64 and f32).
- Test problem catalog (204 problems from scipy's `_tstutils.py`), fixtures with an mpmath oracle and
  scipy values, fixture and spec checks in the gate.
