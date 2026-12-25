import { call, engine } from "./engine.ts";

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
