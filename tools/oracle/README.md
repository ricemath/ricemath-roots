# tools/oracle

Python tools that make the fixtures. They need mpmath and scipy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `problems.py` | The only Python definition of the test problems: each family in mpmath (value, noise scale, flat zone of the float code) and the rows (id, parameters, bracket, starting point). |
| `gen_fixtures.py` | Writes `tests/fixtures/problems.tsv` (f64), `tests/fixtures/problems_f32.tsv` (f32) and `tests/fixtures/MANIFEST`. Route O: mpmath bisection at 60 digits with a sign check. Route X: scipy `brentq` and `toms748` on scipy's own functions. Checks its own rows against scipy's `_tstutils.py` (bracket, parameters, x0) and route X against route O. |

Run from the repository root (about 10 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

Use `--density K` (a positive integer, default 1) to retain the original rows and add parameter or bracket samples between them, with unchanged oracle routes and tolerances and density recorded in each dense file header.
For K greater than 1, `--out DIR` is required and must name a separate folder outside `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense-fixtures`.

A change of `problems.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Solver rows do not run it and do not edit this directory.

`gen_polynomial.py` writes `tests/fixtures_polynomial/polynomial_roots.tsv` and its own `MANIFEST` (mpmath, 60 digits; about 35 seconds): `nice -n 10 python3 -I tools/oracle/gen_polynomial.py --date YYYY-MM-DD`. `tools/check_fixtures.py` checks both manifests.
