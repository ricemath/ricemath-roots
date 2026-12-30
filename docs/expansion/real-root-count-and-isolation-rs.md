# Real root count and isolation (Rust, module `sturm`)

Task ROOTS-REAL-ROOT-COUNT-AND-ISOLATION-RS. File: `src/sturm.rs`. Tests: `tests/sturm.rs`. Fixture:
`tests/fixtures_sturm/sturm.tsv`, made by `tools/oracle/gen_sturm.py` (Python integers and `fractions.Fraction`;
no code shared with the crate).

## Signatures (constant term first, `i64` coefficients, degree at most 30)

```rust
pub const MAX_DEGREE: usize = 30;
pub enum SturmError { InvalidInput { reason: &'static str }, Overflow }
pub struct RefinedRoot { pub root: f64, pub width: f64 }
pub fn square_free_part(c: &[i64], out: &mut [i128]) -> Result<usize, SturmError>
pub fn has_multiple_root(c: &[i64]) -> Result<bool, SturmError>
pub fn sturm_sequence(c: &[i64], seq_out: &mut [[i128; 31]; 31]) -> Result<usize, SturmError>
pub fn count_real_roots(c: &[i64]) -> Result<usize, SturmError>
pub fn count_real_roots_rational(num: &[i64], den: &[i64]) -> Result<usize, SturmError>
pub fn count_real_roots_in(c: &[i64], a_num: i64, a_den: i64, b_num: i64, b_den: i64) -> Result<usize, SturmError>
pub fn count_real_roots_in_rational(num: &[i64], den: &[i64], a_num: i64, a_den: i64, b_num: i64, b_den: i64) -> Result<usize, SturmError>
pub fn count_positive_roots(c: &[i64]) -> Result<usize, SturmError>
pub fn count_negative_roots(c: &[i64]) -> Result<usize, SturmError>
pub fn sign_changes(c: &[i64]) -> usize
pub fn root_bound(c: &[i64]) -> Result<f64, SturmError>
pub fn isolate_real_roots(c: &[i64], intervals_out: &mut [(f64, f64)]) -> Result<usize, SturmError>
pub fn refine_real_roots(c: &[i64], intervals: &[(f64, f64)], tolerance: f64, roots_out: &mut [RefinedRoot]) -> Result<usize, SturmError>
pub fn real_roots(c: &[i64], roots_out: &mut [RefinedRoot]) -> Result<usize, SturmError>
```

Intervals are `(lo, hi]`; a root exactly at the dyadic end `x` is the point interval `(x, x)`. An interval
after such a root may start at that root (`lo` excluded). `refine_real_roots` moves `lo` inward in that case.

## Decisions and notes

- Error type: `polynomial` uses `Error<T>`, which has no `Overflow` and is `#[non_exhaustive]` but shared by
  every solver and the C API. This module has its own `SturmError` (`InvalidInput`, `Overflow`) so that no
  present name or match changes. The `capi/` row can map both.
- Drafts in `docs/sverif/proposed/` (`brent_batch`, `expand_bracket_bounded`, `secant`, `solve_level`,
  `solve_near`) name no function of this task: none moved, none merged.
- `refine_real_roots` uses `brent` of the crate (not TOMS 748) on the `f64` Horner value of the square-free
  part, with the relative tolerance of 2 machine epsilons. When the Horner value cannot shrink the bracket
  further, the bracket reached is reported in `width`.
- Product of `(x - i)`, i = 1 to 10 (coefficients up to 12 753 576): the test accepts the count 10 or
  `Overflow`. The pseudo-remainder chain grows fast (an intermediate member of a degree-8 polynomial with
  6-digit coefficients already needs about 10^17 and the next step overflows `i128`); the measured result is
  recorded by the test `product_one_to_ten`, which fails on any other number.
- Close roots of a high degree make the dyadic points need `x^n` with a large power of two: `Overflow`.
- Uncertainty (`_u`, `_propagate`) and `_f32` versions: not added. The counts are exact integers with no
  uncertainty; `real_roots` takes integer coefficients, so there is no input uncertainty to propagate; `f32`
  would give no gain over `i64` inputs.
- `f64` coefficients are not accepted (a later step): a double has an exact value but the scaled integers
  overflow fast.
- Spec file: the crate `spec/` holds solver specs with routes O, X and P; this task adds none (it is not an
  iterative solver). Citations: Sturm's theorem, `read: via` this task text (Wikipedia article read on
  2026-12-24, locator `missing`). Pseudo-remainder sign rule: derived for the task text, not read. Descartes'
  rule and the Cauchy bound: from memory, not read; the tests compare them with the Sturm count and the roots.

## Accuracy (measured by `tests/sturm.rs`)

- 100 fixture rows, 3 intervals each: every count is the exact count or the error `Overflow`; at least 80
  rows give exact counts (86 measured; the others give `Overflow`).
- Refined roots of well-separated rows (all roots real, 1 or more apart) are within 4 ulp. Roots with other
  roots or complex roots close by lose digits to the Horner evaluation in `f64`.

## Left out

`f64` and rational input for `isolate_real_roots` and `real_roots` (only the counts have `_rational` forms),
the C API and the language ports (next tasks), a Sturm count that avoids `i128` growth (a subresultant or
modular method).

## Languages that have these functions now (task ROOTS-REAL-ROOT-COUNT-AND-ISOLATION-C-BINDINGS)

- Perl (`perl/`, module `Math::RiceMath::Roots`): the same 12 functions; the class `Overflow` for status 8. The native test needs FFI::Platypus and was not run where this was written.
- Java (`java/`): the same 12 functions; `ErrorKind.OVERFLOW` for status 8.
- C# (`csharp/`): the same 12 functions; `ErrorKind.Overflow` for status 8.
- C library (`capi/`): all functions except `sturm_sequence` and `square_free_part` (128-bit results), with the status 8 `Overflow`.
- Python (ctypes, both backends): the same 12 functions; `OverflowError` for status 8.
- Fortran (`fortran/`, module `ricemath_roots`): the same 12 functions, direct `bind(C)` interfaces.
- MATLAB and Octave (`matlab/`, package `ricemath.roots`): the same 12 functions; the identifier `ricemath:roots:overflow` for status 8.
- R (`r/`): the same 12 functions as `roots_<name>`; the condition class `ricemath_roots_overflow` for status 8.
- COBOL (`cobol/`): the same 12 functions by C name; `RM-ROOTS-OVERFLOW` for status 8; the test is `cobol/test/sturm.cob`.
- Go (`go/sturm.go`): all 14 functions as a native port (`big.Int` for the 128-bit values); `*OverflowError` for overflow; the test is `go/sturm_test.go`.
- JavaScript and WebAssembly (`wasm/`): the same 12 functions (not `sturm_sequence` and `square_free_part`: 128-bit results); `STATUS.OVERFLOW` for status 8; the test is `wasm/tests/sturm.mjs`.
- Ada (`ada/src/ricemath_roots-sturm.ads`): all 14 functions as a native port (`Int128` for the 128-bit values); `Status = Overflow` for overflow; the test is `ada/tests/src/test_sturm.adb`.
- Excel add-in (`excel/`): the same 12 functions as `ROOTS.COUNT_REAL_ROOTS`, `ROOTS.REAL_ROOTS` and others (not `sturm_sequence` and `square_free_part`); `#VALUE!` for overflow, `#NUM!` for invalid input; the test is `excel/tests/sturm.test.ts`.
- There is no `excel-xll/` folder, so the Excel XLL has none.
