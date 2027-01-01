# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| SciPy, `scipy/optimize/_tstutils.py` | 1.16.3 | BSD-3-Clause | source, docstrings | the test problems (Alefeld, Potra and Shi 1995; Chandrupatla 1997; five fixed "original" problems): definitions, parameters, brackets, starting points, ids; route X computes with scipy's own functions |
| SciPy, `scipy/optimize/_zeros_py.py`, `_chandrupatla.py`, `_bracket.py` | 1.16.3 | BSD-3-Clause | docstrings and reference lists; code for behaviour only | the behaviour to match (termination rule and defaults of `brentq`; Halley step of `newton`; growth factor of `_bracket_root`); citations taken from them are marked `read: via scipy` |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (route O), imported by `tools/oracle/gen_fixtures.py` |
| MINPACK | netlib | BSD-like (MINPACK licence) | source | allowed by the owner for later rows; not read so far |
| Papers: Brent 1973, Alefeld-Potra-Shi 1995, Chandrupatla 1997, Oliveira-Takahashi 2020, Ridders 1979 | as published | not code | text | the methods; none of them was read for the seed (see `spec/*.yaml`, `read: via`) |
| Rust crate `libm`, `src/math/log2.rs` and `src/math/log2f.rs` | 0.2.16 | MIT / Apache-2.0, with Sun notice | source, read directly | Go port in `go/libm.go`; Ada port in `ada/src/ricemath_roots-libm_log2.adb`; Blood port in `blood/roots/log2.blood`, made from `go/libm.go` |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public documentation | not code | documentation | used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
<!-- parts -->

## Library dependencies

| Crate | Version | Licence | Approval | Use |
|---|---|---|---|---|
| `libm` | 0.2 | MIT / Apache-2.0 | owner decision, 2026-11-28 | all transcendental math, bit-identical on every platform |
| `ricemath-core` (as `num_core`) | 0.1.0 (path `vendor/generated/num-core`) | MIT OR Apache-2.0 | owner decision D44, 2026-12-01: build `ricemath-core` and use it as a dependency in all crates | shared numeric core of the ricemath crates |

The Rust code is written new from the description of each method. SciPy is a reference for behaviour and for
the oracle, not a text to translate line by line.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), the ACM TOMS
algorithm 748 Fortran code (ACM licence), GSL and any other GPL or LGPL code, the source of Boost. Their
existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of the ACM TOMS 748 code or of Boost while writing this repository.
