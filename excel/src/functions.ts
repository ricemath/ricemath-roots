import { call, engine, fail } from "./engine.ts";

// The f64 side of the wasm wrapper has no member for attach_derivative: it takes a Dual number,
// and wasm/js/README.md lists it as "Not in this language". No custom function can bind it yet.

/** Public functions of the Rust crate that the wrapper does not export. */
export const MISSING_FROM_WRAPPER: readonly string[] = ["attach_derivative"];

/** Joins real parts and imaginary parts into rows of two cells: real part, imaginary part. */
function rows(re: readonly number[], im: readonly number[]): number[][] {
  return re.map((r, i): number[] => [r, im[i] ?? 0]);
}

/** Reads the cells of a row, a column or a block, in row order. */
function cells(values: readonly (readonly number[])[]): number[] {
  return values.flat();
}

/**
 * Finds both roots of a x^2 + b x + c. Each row of the result holds the real part and the imaginary part of one root.
 * @customfunction QUADRATIC_ROOTS
 * @param {number} a - The coefficient of x^2. It is not 0.
 * @param {number} b - The coefficient of x.
 * @param {number} c - The constant term.
 * @returns {number[][]} Two rows: real part and imaginary part of each root.
 */
export function quadraticRoots(a: number, b: number, c: number): number[][] {
  const r = call(() => engine().quadraticRoots(a, b, c));
  return rows(r.re, r.im);
}

/**
 * Finds the three roots of a x^3 + b x^2 + c x + d. Each row of the result holds the real part and the imaginary part of one root.
 * @customfunction CUBIC_ROOTS
 * @param {number} a - The coefficient of x^3. It is not 0.
 * @param {number} b - The coefficient of x^2.
 * @param {number} c - The coefficient of x.
 * @param {number} d - The constant term.
 * @returns {number[][]} Three rows: real part and imaginary part of each root. The real root is first.
 */
export function cubicRoots(a: number, b: number, c: number, d: number): number[][] {
  const r = call(() => engine().cubicRoots(a, b, c, d));
  return rows(r.re, r.im);
}

/**
 * Finds all roots of a polynomial, real and complex. Give the coefficients with the constant term first.
 * @customfunction POLYNOMIAL_ROOTS
 * @param {number[][]} coefficients - The coefficients, constant term first, in one row or one column. At least 2 and at most 129 cells. The last one is not 0.
 * @returns {number[][]} One row for each root: real part and imaginary part.
 */
export function polynomialRoots(coefficients: number[][]): number[][] {
  const r = call(() => engine().polynomialRoots(cells(coefficients)));
  return rows(r.re, r.im);
}

/**
 * Gives, for each root, a bound for the distance to the nearest true root of the polynomial.
 * @customfunction POLYNOMIAL_ROOT_ERRORS
 * @param {number[][]} coefficients - The coefficients, constant term first, in one row or one column.
 * @param {number[][]} roots - The roots, one row for each root: real part and imaginary part.
 * @returns {number[][]} One row for each root, with one cell: the distance bound.
 */
export function polynomialRootErrors(coefficients: number[][], roots: number[][]): number[][] {
  const re = roots.map((row): number => row[0] ?? Number.NaN);
  const im = roots.map((row): number => row[1] ?? Number.NaN);
  const bounds = call(() => engine().polynomialRootErrors(cells(coefficients), re, im));
  return bounds.map((bound): number[] => [bound]);
}

/**
 * Gives the length of the scratch memory that a polynomial of the given degree needs.
 * @customfunction POLYNOMIAL_ROOTS_WORK_LEN
 * @param {number} degree - The degree of the polynomial, 1 or more.
 * @returns {number} Three times the degree plus one.
 */
export function polynomialRootsWorkLen(degree: number): number {
  return call(() => engine().polynomialRootsWorkLen(degree));
}

/** Gives the cells of a block as whole numbers for the exact functions. */
function whole(values: readonly (readonly number[])[]): number[] {
  return cells(values);
}

/** Fails with #N/A when a polynomial has no real root: a cell range cannot be empty. */
function nonEmpty<T>(rowsOut: T[]): T[] {
  if (rowsOut.length === 0) {
    return fail("#N/A", "no real root");
  }
  return rowsOut;
}

/**
 * Counts the distinct real roots of a polynomial with whole-number coefficients. Give the coefficients in one row or one column, constant term first. Example: 1, -3, 0, 1 gives 3.
 * @customfunction COUNT_REAL_ROOTS
 * @param {number[][]} coefficients - Whole numbers, constant term first. At most 31 cells. The last one is not 0.
 * @returns {number} The number of distinct real roots.
 */
export function countRealRoots(coefficients: number[][]): number {
  return call(() => engine().countRealRoots(whole(coefficients)));
}

/**
 * Counts the distinct real roots above 0 of a polynomial with whole-number coefficients, constant term first.
 * @customfunction COUNT_POSITIVE_ROOTS
 * @param {number[][]} coefficients - Whole numbers, constant term first. At most 31 cells. The last one is not 0.
 * @returns {number} The number of distinct roots above 0.
 */
export function countPositiveRoots(coefficients: number[][]): number {
  return call(() => engine().countPositiveRoots(whole(coefficients)));
}

/**
 * Counts the distinct real roots below 0 of a polynomial with whole-number coefficients, constant term first.
 * @customfunction COUNT_NEGATIVE_ROOTS
 * @param {number[][]} coefficients - Whole numbers, constant term first. At most 31 cells. The last one is not 0.
 * @returns {number} The number of distinct roots below 0.
 */
export function countNegativeRoots(coefficients: number[][]): number {
  return call(() => engine().countNegativeRoots(whole(coefficients)));
}

/**
 * Counts the sign changes of the coefficients, zeros skipped (Descartes' rule). It bounds the positive roots.
 * @customfunction SIGN_CHANGES
 * @param {number[][]} coefficients - Whole numbers, constant term first.
 * @returns {number} The number of sign changes.
 */
export function signChanges(coefficients: number[][]): number {
  return call(() => engine().signChanges(whole(coefficients)));
}

/**
 * Counts the distinct real roots in the interval (a, b] with a = a_num / a_den and b = b_num / b_den.
 * @customfunction COUNT_REAL_ROOTS_IN
 * @param {number[][]} coefficients - Whole numbers, constant term first.
 * @param {number} aNum - Numerator of a, a whole number.
 * @param {number} aDen - Denominator of a, a whole number that is not 0.
 * @param {number} bNum - Numerator of b, a whole number.
 * @param {number} bDen - Denominator of b, a whole number that is not 0.
 * @returns {number} The number of distinct roots in (a, b]. a must be below b.
 */
export function countRealRootsIn(
  coefficients: number[][],
  aNum: number,
  aDen: number,
  bNum: number,
  bDen: number,
): number {
  return call(() => engine().countRealRootsIn(whole(coefficients), aNum, aDen, bNum, bDen));
}

/**
 * Counts the distinct real roots of a polynomial whose coefficient i is numerators[i] / denominators[i].
 * @customfunction COUNT_REAL_ROOTS_RATIONAL
 * @param {number[][]} numerators - Whole numbers, constant term first.
 * @param {number[][]} denominators - Whole numbers, not 0, same number of cells.
 * @returns {number} The number of distinct real roots.
 */
export function countRealRootsRational(numerators: number[][], denominators: number[][]): number {
  return call(() => engine().countRealRootsRational(whole(numerators), whole(denominators)));
}

/**
 * Counts the distinct real roots in (a, b] of a polynomial with rational coefficients.
 * @customfunction COUNT_REAL_ROOTS_IN_RATIONAL
 * @param {number[][]} numerators - Whole numbers, constant term first.
 * @param {number[][]} denominators - Whole numbers, not 0, same number of cells.
 * @param {number} aNum - Numerator of a, a whole number.
 * @param {number} aDen - Denominator of a, a whole number that is not 0.
 * @param {number} bNum - Numerator of b, a whole number.
 * @param {number} bDen - Denominator of b, a whole number that is not 0.
 * @returns {number} The number of distinct roots in (a, b].
 */
export function countRealRootsInRational(
  numerators: number[][],
  denominators: number[][],
  aNum: number,
  aDen: number,
  bNum: number,
  bDen: number,
): number {
  return call(() =>
    engine().countRealRootsInRational(
      whole(numerators),
      whole(denominators),
      aNum,
      aDen,
      bNum,
      bDen,
    ),
  );
}

/**
 * Tells whether a polynomial has a repeated root.
 * @customfunction HAS_MULTIPLE_ROOT
 * @param {number[][]} coefficients - Whole numbers, constant term first.
 * @returns {boolean} TRUE when a root is repeated.
 */
export function hasMultipleRoot(coefficients: number[][]): boolean {
  return call(() => engine().hasMultipleRoot(whole(coefficients)));
}

/**
 * Gives a number B so that every real and complex root x has absolute value below B.
 * @customfunction ROOT_BOUND
 * @param {number[][]} coefficients - Whole numbers, constant term first.
 * @returns {number} The bound B.
 */
export function rootBound(coefficients: number[][]): number {
  return call(() => engine().rootBound(whole(coefficients)));
}

/**
 * Gives one interval for each distinct real root, rising. Each row holds lo and hi of an interval (lo, hi].
 * @customfunction ISOLATE_REAL_ROOTS
 * @param {number[][]} coefficients - Whole numbers, constant term first.
 * @returns {number[][]} One row for each real root: lo, hi. #N/A when there is none.
 */
export function isolateRealRoots(coefficients: number[][]): number[][] {
  const iv = call(() => engine().isolateRealRoots(whole(coefficients)));
  return nonEmpty(iv.map(({ lo, hi }): number[] => [lo, hi]));
}

/**
 * Refines the intervals of ISOLATE_REAL_ROOTS. Each row of the result holds a root and the width of the last bracket.
 * @customfunction REFINE_REAL_ROOTS
 * @param {number[][]} coefficients - Whole numbers, constant term first.
 * @param {number[][]} intervals - One row for each interval: lo, hi.
 * @param {number} tolerance - Absolute tolerance of x, 0 or more.
 * @returns {number[][]} One row for each interval: root, width.
 */
export function refineRealRoots(
  coefficients: number[][],
  intervals: number[][],
  tolerance: number,
): number[][] {
  const iv = intervals.map((row): { lo: number; hi: number } => ({
    lo: row[0] ?? Number.NaN,
    hi: row[1] ?? Number.NaN,
  }));
  const out = call(() => engine().refineRealRoots(whole(coefficients), iv, tolerance));
  return nonEmpty(out.map(({ root, width }): number[] => [root, width]));
}

/**
 * Gives all distinct real roots of a polynomial with whole-number coefficients. Each row holds a root and the width of its last bracket (0 when exact).
 * @customfunction REAL_ROOTS
 * @param {number[][]} coefficients - Whole numbers, constant term first, in one row or one column. Example: 6, -5, 1 gives the rows 2 and 3.
 * @returns {number[][]} One row for each real root, rising: root, width. #N/A when there is none.
 */
export function realRoots(coefficients: number[][]): number[][] {
  const out = call(() => engine().realRoots(whole(coefficients)));
  return nonEmpty(out.map(({ root, width }): number[] => [root, width]));
}
