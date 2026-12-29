# Use ricemath-roots as an Excel XLL

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. This add-in finds and counts the roots of polynomials in worksheet cells. Engineers, scientists and analysts can use the same formulas across a sheet.

The XLL works with **64-bit Excel for Windows only**. It is not signed and is not published. Build it from this repository.

Choose the [Office.js add-in](excel.md) for Excel on the web, Mac or Windows where custom functions are supported. Choose the XLL for Windows desktop use without a web server. Native calls can be faster on large sheets; no sheet benchmark is promised here. Both add-ins use names in `ROOTS.<ID>`. **Load only one add-in.** The available functions differ: this XLL has the 16 polynomial functions below. It cannot take a worksheet formula as a callback for a scalar or system solver.

## Install

**Owner steps:**

1. Build the XLL with the commands in Technical notes. The output is `target/xll/ricemath_roots.xll`.
2. Copy the XLL to a trusted folder on the Windows computer.
3. The add-in is never signed (owner decision D55). Right-click the downloaded file, select **Properties**, tick **Unblock**, then select **Apply**. Do this before you add the file to Excel. If Unblock is absent, Windows has not marked that copy as downloaded.
4. In Excel, select **File > Options > Add-ins**. Select **Excel Add-ins**, select **Go**, then **Browse**. Select the XLL and tick its name.

Windows SmartScreen or Excel may warn about an unsigned add-in. Check that the file is your own build before you allow it. Follow your organisation's trusted-folder policy. There is no signing step and no certificate placeholder in the build.

## Quick start

Paste this formula into a blank cell. It counts the two roots of `x^2 - 5x + 6`:

```text
=ROOTS.COUNT_REAL_ROOTS({6,-5,1})
```

The cell shows `2`. Coefficients are constant term first. To see an error, paste:

```text
=ROOTS.QUADRATIC(0,0,0)
```

The cell shows `#NUM!`. Give a nonzero leading coefficient to solve a quadratic. Use `=IFERROR(ROOTS.QUADRATIC(0,0,0),"check coefficients")` to show your own error text.

The console harness calls the exported functions for counting, closed-form roots and iterative polynomial roots. It prints numbers with 12 significant digits. Multiple numbers on one line are cells of one output row, from left to right.

<!-- expected output of the XLL harness example -->
```text
=ROOTS.COUNT_REAL_ROOTS({6,-5,1}) | 2
=ROOTS.QUADRATIC(1,-3,2) | 1 2 0 0
=ROOTS.POLYNOMIAL({6,-5,1},100) | 2 3 0 0
=ROOTS.QUADRATIC(0,0,0) | #NUM!
```

## Functions

All inputs are dimensionless in the examples. U means the unit of the unknown `x`; V means the unit of the polynomial value. A coefficient of power i has unit V/U^i. The add-in does not check physical units.

Use a row or column of numeric cells, or an array constant such as `{6,-5,1}`. A rectangular range is read row by row. Do not include labels or empty cells. Whole-number coefficient functions accept at most 64 cells, and their nonzero polynomial degree is at most 30. The floating-point polynomial functions accept at most 64 coefficients (degree 63).

Quadratic and cubic calls put the leading coefficient first. All other coefficient arrays put the constant term first. Results with several cells fill one row; keep these cells empty. Complex results put **all real parts first, then all imaginary parts**, rather than alternating them. Real roots and widths alternate. Use a current Excel version that supports spilled arrays, or select the full output row and confirm an array formula in older Excel.

| Excel name | Arguments (units) | C function |
|---|---|---|
| `ROOTS.HAS_MULTIPLE_ROOT` | `coefficients` (coefficients V/U^i; counts unitless) | `rm_roots_has_multiple_root` |
| `ROOTS.COUNT_REAL_ROOTS` | `coefficients` (coefficients V/U^i; counts unitless) | `rm_roots_count_real_roots` |
| `ROOTS.COUNT_REAL_ROOTS_RATIONAL` | `numerators,denominators` (coefficients V/U^i; counts unitless) | `rm_roots_count_real_roots_rational` |
| `ROOTS.COUNT_REAL_ROOTS_IN` | `coefficients,a_num,a_den,b_num,b_den` (coefficients V/U^i; bounds U) | `rm_roots_count_real_roots_in` |
| `ROOTS.COUNT_REAL_ROOTS_IN_RATIONAL` | `numerators,denominators,a_num,a_den,b_num,b_den` (coefficients V/U^i; bounds U) | `rm_roots_count_real_roots_in_rational` |
| `ROOTS.COUNT_POSITIVE_ROOTS` | `coefficients` (coefficients V/U^i; counts unitless) | `rm_roots_count_positive_roots` |
| `ROOTS.COUNT_NEGATIVE_ROOTS` | `coefficients` (coefficients V/U^i; counts unitless) | `rm_roots_count_negative_roots` |
| `ROOTS.SIGN_CHANGES` | `coefficients` (coefficients V/U^i; counts unitless) | `rm_roots_sign_changes` |
| `ROOTS.ROOT_BOUND` | `coefficients` (coefficients V/U^i; counts unitless) | `rm_roots_root_bound` |
| `ROOTS.QUADRATIC` | `a,b,c` (coefficients V/U^i; counts unitless) | `rm_roots_quadratic` |
| `ROOTS.CUBIC` | `a,b,c,d` (coefficients V/U^i; counts unitless) | `rm_roots_cubic` |
| `ROOTS.POLYNOMIAL` | `coefficients,max_iter` (coefficients V/U^i; counts unitless) | `rm_roots_polynomial` |
| `ROOTS.POLYNOMIAL_ERRORS` | `coefficients,re,im` (coefficients V/U^i; counts unitless) | `rm_roots_polynomial_errors` |
| `ROOTS.ISOLATE_REAL_ROOTS` | `coefficients,intervals_out` (coefficients V/U^i; counts unitless) | `rm_roots_isolate_real_roots` |
| `ROOTS.REFINE_REAL_ROOTS` | `coefficients,intervals,tolerance,roots_out` (coefficients V/U^i; counts unitless) | `rm_roots_refine_real_roots` |
| `ROOTS.REAL_ROOTS` | `coefficients,roots_out` (coefficients V/U^i; counts unitless) | `rm_roots_real_roots` |

These Rust-only calls have no separate worksheet function. Use the index above for worksheet names.

Not in this language: attach_derivative, bisect, brent, chandrupatla, expand_bracket, halley, itp, newton, ridders, toms748

### `has_multiple_root` (`ROOTS.HAS_MULTIPLE_ROOT`)

**In plain words:** Tells if a polynomial has a repeated root.

**Call:** `=ROOTS.HAS_MULTIPLE_ROOT(coefficients)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |

**Result:** TRUE if a root is repeated; otherwise FALSE.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.HAS_MULTIPLE_ROOT({6,-5,1})
```

```text
FALSE
```

**Method:** the gcd chain of `square_free_part`.

### `count_real_roots` (`ROOTS.COUNT_REAL_ROOTS`)

**In plain words:** Counts the distinct real roots of a polynomial exactly.

**Call:** `=ROOTS.COUNT_REAL_ROOTS(coefficients)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.COUNT_REAL_ROOTS({6,-5,1})
```

```text
2
```

**Method:** Sturm's theorem on the square-free part.

### `count_real_roots_rational` (`ROOTS.COUNT_REAL_ROOTS_RATIONAL`)

**In plain words:** Counts the distinct real roots of a polynomial with rational coefficients.

**Call:** `=ROOTS.COUNT_REAL_ROOTS_RATIONAL(numerators,denominators)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| numerators | numeric range | V/U^i | Numerators of the coefficients. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |
| denominators | numeric range | 1 | Denominators of the coefficients. | Same length as numerators; each value a nonzero whole number with absolute value at most 2^53. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.COUNT_REAL_ROOTS_RATIONAL({6,-5,1},{1,1,1})
```

```text
2
```

**Method:** scaling by the lcm, then Sturm's theorem.

### `count_real_roots_in` (`ROOTS.COUNT_REAL_ROOTS_IN`)

**In plain words:** Counts the distinct real roots in a half-open interval `(a, b]`.

**Call:** `=ROOTS.COUNT_REAL_ROOTS_IN(coefficients,a_num,a_den,b_num,b_den)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |
| a_num | whole number | U | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |
| a_den | whole number | 1 | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |
| b_num | whole number | U | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |
| b_den | whole number | 1 | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.COUNT_REAL_ROOTS_IN({6,-5,1},0,1,5,2)
```

```text
1
```

**Method:** Sturm's theorem with exact signs at rational points.

### `count_real_roots_in_rational` (`ROOTS.COUNT_REAL_ROOTS_IN_RATIONAL`)

**In plain words:** Counts the distinct real roots in `(a, b]` for rational coefficients.

**Call:** `=ROOTS.COUNT_REAL_ROOTS_IN_RATIONAL(numerators,denominators,a_num,a_den,b_num,b_den)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| numerators | numeric range | V/U^i | Numerators of the coefficients. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |
| denominators | numeric range | 1 | Denominators of the coefficients. | Same length as numerators; each value a nonzero whole number with absolute value at most 2^53. |
| a_num | whole number | U | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |
| a_den | whole number | 1 | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |
| b_num | whole number | U | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |
| b_den | whole number | 1 | Part of a rational interval end. | Absolute value at most 2^53; denominators nonzero; a < b. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.COUNT_REAL_ROOTS_IN_RATIONAL({6,-5,1},{1,1,1},0,1,5,2)
```

```text
1
```

**Method:** Scale rational coefficients to integers, then count with the Sturm sequence at the two bounds.

### `count_positive_roots` (`ROOTS.COUNT_POSITIVE_ROOTS`)

**In plain words:** Counts the distinct roots in `(0, +infinity)`.

**Call:** `=ROOTS.COUNT_POSITIVE_ROOTS(coefficients)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.COUNT_POSITIVE_ROOTS({6,-5,1})
```

```text
2
```

**Method:** Sturm's theorem.

### `count_negative_roots` (`ROOTS.COUNT_NEGATIVE_ROOTS`)

**In plain words:** Counts the distinct roots in `(-infinity, 0)`.

**Call:** `=ROOTS.COUNT_NEGATIVE_ROOTS(coefficients)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.COUNT_NEGATIVE_ROOTS({6,-5,1})
```

```text
0
```

**Method:** Sturm's theorem.

### `sign_changes` (`ROOTS.SIGN_CHANGES`)

**In plain words:** Counts the sign changes of the coefficients (rule of Descartes).

**Call:** `=ROOTS.SIGN_CHANGES(coefficients)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |

**Result:** A count as one numeric cell.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.SIGN_CHANGES({6,-5,1})
```

```text
2
```

**Method:** Descartes' rule of signs (from memory, not read).

### `root_bound` (`ROOTS.ROOT_BOUND`)

**In plain words:** Gives a bound for the size of all roots.

**Call:** `=ROOTS.ROOT_BOUND(coefficients)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |

**Result:** One number in U. Every root has absolute value below this bound.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.ROOT_BOUND({6,-5,1})
```

```text
7
```

**Method:** the Cauchy bound (from memory, not read).

### `quadratic_roots` (`ROOTS.QUADRATIC`)

**In plain words:** Finds the two roots of `a x^2 + b x + c`, real or complex. Use it for degree 2.

**Call:** `=ROOTS.QUADRATIC(a,b,c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | number | V/U^2 | Coefficient in descending power order. | Finite; a must be nonzero. |
| b | number | V/U^1 | Coefficient in descending power order. | Finite. |
| c | number | V/U^0 | Coefficient in descending power order. | Finite. |

**Result:** One row: all real parts, then all imaginary parts, in U. There are twice as many cells as roots. POLYNOMIAL does not promise sorted roots.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.QUADRATIC(1,-3,2)
```

```text
1 2 0 0
```

**Method:** `q = -(b + sign(b) sqrt(D)) / 2` with `D = b^2 - 4ac`. The roots are `q / a` and `c / q`, so no digits are lost by cancellation. `D` uses an exact product split, and a power of 2 scales the coefficients so `D` cannot overflow.

### `cubic_roots` (`ROOTS.CUBIC`)

**In plain words:** Finds the three roots of `a x^3 + b x^2 + c x + d`, real or complex. Use it for degree 3.

**Call:** `=ROOTS.CUBIC(a,b,c,d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | number | V/U^3 | Coefficient in descending power order. | Finite; a must be nonzero. |
| b | number | V/U^2 | Coefficient in descending power order. | Finite. |
| c | number | V/U^1 | Coefficient in descending power order. | Finite. |
| d | number | V/U^0 | Coefficient in descending power order. | Finite. |

**Result:** One row: all real parts, then all imaginary parts, in U. There are twice as many cells as roots. POLYNOMIAL does not promise sorted roots.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.CUBIC(1,-6,11,-6)
```

```text
1 2 3 0 0 0
```

**Method:** It finds one real root in a bracket (`brent`), polishes it, divides the cubic by `(x - root)` and solves the quadratic that remains. A complex pair is refined against the whole cubic.

### `polynomial_roots` (`ROOTS.POLYNOMIAL`)

**In plain words:** Finds all roots of a polynomial of any degree, real and complex, at the same time. Use it when the degree is 4 or more.

**Call:** `=ROOTS.POLYNOMIAL(coefficients,max_iter)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Finite values; 2 to 64 cells; last coefficient nonzero. |
| max_iter | whole number | count | Maximum number of sweeps. | 1 to 1000000. |

**Result:** One row: all real parts, then all imaginary parts, in U. There are twice as many cells as roots. POLYNOMIAL does not promise sorted roots.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below. If the iteration limit is reached, increase max_iter.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.POLYNOMIAL({6,-5,1},100)
```

```text
2 3 0 0
```

**Method:** Aberth-Ehrlich iteration. With `N_k = p(z_k) / p'(z_k)`, each root moves by `w_k = N_k / (1 - N_k * sum of 1 / (z_k - z_j))`. The start values lie on circles whose radii come from the upper convex hull of `(i, ln |c_i|)`. A root stops when `|p(z)|` is at or below `4 n eps` times the Horner sum of `|c_i| |z|^i`.

### `polynomial_root_errors` (`ROOTS.POLYNOMIAL_ERRORS`)

**In plain words:** Gives, for each root, a bound for the distance to the nearest true root. Use it after `polynomial_roots`.

**Call:** `=ROOTS.POLYNOMIAL_ERRORS(coefficients,re,im)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Finite values; 2 to 64 cells; last coefficient nonzero. |
| re | numeric range | U | Real parts of roots. | Exactly degree cells; at most 63. |
| im | numeric range | U | Imaginary parts of roots. | Exactly degree cells; at most 63. |

**Result:** One row of distance bounds in U, one for each input root. These bounds use floating-point evaluation.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.POLYNOMIAL_ERRORS({6,-5,1},{2,3},{0,0})
```

```text
0 0
```

**Method:** The sum of `1 / (z - root_i)` is `p'(z) / p(z)`, so the nearest root is at most `n |p(z) / p'(z)|` away.

### `isolate_real_roots` (`ROOTS.ISOLATE_REAL_ROOTS`)

**In plain words:** Finds one interval for each distinct real root, in rising order.

**Call:** `=ROOTS.ISOLATE_REAL_ROOTS(coefficients,intervals_out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |
| intervals_out | whole number | count | Maximum number of result pairs. | 1 to 64; at least the number of roots or input intervals. |

**Result:** One row of lo,hi pairs in U, in rising order. Each (lo,hi] contains one distinct real root; a point interval denotes an exact root.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.ISOLATE_REAL_ROOTS({6,-5,1},2)
```

```text
2 2 3 3
```

**Method:** start with `(-B, B]`, `B` the next power of two above `root_bound`; halve at dyadic points with exact counts.

### `refine_real_roots` (`ROOTS.REFINE_REAL_ROOTS`)

**In plain words:** Refines isolating intervals to roots.

**Call:** `=ROOTS.REFINE_REAL_ROOTS(coefficients,intervals,tolerance,roots_out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |
| intervals | numeric range | U | Pairs lo,hi from ISOLATE_REAL_ROOTS. | Even number of cells, at most 128; valid isolating intervals. |
| tolerance | number | U | Requested maximum interval width. | Finite and at least 0; 0 asks for the smallest reached width. |
| roots_out | whole number | count | Maximum number of result pairs. | 1 to 64; at least the number of roots or input intervals. |

**Result:** One row of root,width pairs in U, in rising order. Width is the reached interval width.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.REFINE_REAL_ROOTS({6,-5,1},{2,2,3,3},1e-12,2)
```

```text
2 0 3 0
```

**Method:** Brent's method on the `f64` Horner value of the square-free part.

### `real_roots` (`ROOTS.REAL_ROOTS`)

**In plain words:** Finds all distinct real roots of an integer polynomial with a proof of their count.

**Call:** `=ROOTS.REAL_ROOTS(coefficients,roots_out)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| coefficients | numeric range | V/U^i | Coefficients, constant term first. | Whole numbers; absolute value at most 2^53; at most 64 cells; nonzero polynomial degree at most 30. |
| roots_out | whole number | count | Maximum number of result pairs. | 1 to 64; at least the number of roots or input intervals. |

**Result:** One row of root,width pairs in U, in rising order. Width is the reached interval width.

**Errors:** `#NUM!`: a numeric input is outside the limits, the polynomial is zero, or exact integer arithmetic overflows. Check the limits and reduce the coefficient sizes. `#VALUE!`: a range contains text, an input cannot be read, or the calculation fails. Use numeric cells and see Errors below.

**Example:** Paste the formula; the line after it shows the cells with 12 significant digits.

```text
=ROOTS.REAL_ROOTS({6,-5,1},2)
```

```text
2 0 3 0
```

**Method:** `isolate_real_roots`, then `refine_real_roots` with tolerance 0.

## Errors

| Cell error | Cause | Fix |
|---|---|---|
| `#NUM!` | A number violates a limit, no numeric result exists, or checked integer arithmetic overflows. C status 3 or 8. | Check the function input table. Reduce integer sizes or use a lower degree. |
| `#VALUE!` | A range has a nonnumeric cell, coercion fails, memory cannot be allocated, or another C status is returned. | Remove labels and blank cells. For POLYNOMIAL, increase max_iter if needed. |

The XLL exposes cell errors, not a C error-detail record. C status numbers are: 0 OK, 1 no sign change, 2 nonfinite value, 3 invalid input, 4 iteration limit, 5 null pointer, 6 panic, 7 insufficient workspace, 8 overflow. The XLL maps 3 and 8 to `#NUM!` and all other nonzero statuses to `#VALUE!`. Range conversion can also produce either error before a C call.

There is no worksheet enum argument. In the C API, stop values are 0 exact zero, 1 tolerance, 2 no progress. This XLL does not return stop values.

## Number types

Excel numbers use 64-bit binary floating point (`f64`). There is no `f32` worksheet form. Integer inputs must be whole numbers with absolute value at most `2^53` (`9007199254740992`). Larger integers give `#NUM!`; Excel cannot preserve every larger integer. Integer counting uses checked 128-bit intermediate values. It reports overflow rather than a wrong count.

## Accuracy

Counting is exact when the integer calculation succeeds. Root values use floating-point arithmetic and can be rounded. Repeated or close roots can lose accuracy. A root,width pair reports the reached interval width; a small width is not a general proof of a small polynomial residual. The examples print 12 significant digits; Excel cell formatting may show fewer. The library does not assign physical units.

## Release notes

The repository contains the XLL and its console tests. It is not signed and has no published binary. This page documents the 16 registered polynomial functions. Office.js has more functions; it is a separate add-in.

## Help

Check the input table and Errors section first. See the [C API page](c-api.md) for the underlying calls, and the [function guide](pages/functions.md) for the methods. Report a problem with the formula, its input cells, the Excel version and the cell error. Do not send private worksheet data.

## Technical notes

### Build

Run from the repository root on a host with Rust, the `x86_64-pc-windows-gnu` target, mingw-w64 GCC, clang-tidy, cppcheck and wine. The full gate checks all languages:

```sh
tools/gate.sh
```

The XLL step builds the static C library and links the file with `-static-libgcc`. Its output is `target/xll/ricemath_roots.xll`. To build the file alone with the same C warning flags:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-roots-capi
XLL_CC=x86_64-w64-mingw32-gcc
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB=target/x86_64-pc-windows-gnu/release/libricemath_roots_capi.a
XLL_NATIVE=$(cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-roots-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
test -n "$XLL_NATIVE"
mkdir -p target/xll
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_roots.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
```

### The declarations

`excel-xll/src/xll_abi.h` contains original declarations written from the public Excel C API reference listed in `PROVENANCE.md`. No Microsoft SDK file is used, read, copied or fetched. The declarations describe only the interface facts needed by this add-in. Compile-time size checks pin XCHAR to 2 bytes, pointers to 8 bytes, XLOPER12 to 32 bytes and its type field to offset 24. They reject a different layout.

### Lint and tests

The gate uses the GCC flags above with warnings as errors. It runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck with the win64 platform and C11. A lint exception must have the form `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The harness supplies the Excel callback, checks registration, calls the exported UDFs and compares them with the C library. The document check reads this page from the gate's working folder (the repository root), checks every registered id and compares the marked output block. A mismatch prints the first differing line with the page and XLL values. The catalog file contains callback-solver results; those methods have no XLL exports and are counted as unregistered, not as successful UDF replays.

After building, run the same harness commands as the gate:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-roots-wasm --features catalog --example catalog_results > target/xll/fixture_results.tsv
mkdir -p target/xll/wine target/xll/run
env -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$PWD/target/xll/run" TMPDIR="$PWD/target/xll/run" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_roots.xll target/xll/fixture_results.tsv tests/fixtures
```

The wine prefix is `target/xll/wine`. The DLL overrides disable mscoree and mshtml; the harness does not need either component. The gate fails if a required tool is missing. Run `python3 -I tools/check_pages.py` to check the user page format.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
