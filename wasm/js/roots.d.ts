export declare const STATUS: Readonly<{
  OK: 0;
  NO_SIGN_CHANGE: 1;
  NON_FINITE_VALUE: 2;
  INVALID_INPUT: 3;
  ITERATION_LIMIT: 4;
  NULL_POINTER: 5;
  PANIC: 6;
  UNKNOWN_ERROR: 7;
  OVERFLOW: 8;
  UNKNOWN_METHOD: 100;
}>;

export interface Options {
  xtol?: number;
  rtol?: number;
  maxIter?: number;
}
export interface Root {
  root: number;
  value: number;
  lo: number;
  hi: number;
  iterations: number;
  evaluations: number;
  stop: 'none' | 'exact_zero' | 'tolerance' | 'no_progress';
}
export interface Bracket {
  lo: number;
  hi: number;
  fLo: number;
  fHi: number;
  evaluations: number;
}
export type Fn = (x: number) => number;
export type FnD1 = (x: number) => [number, number];
export type FnD2 = (x: number) => [number, number, number];
export interface Solvers {
  defaults(): Required<Options>;
  bisect(f: Fn, a: number, b: number, options?: Options): Root;
  brent(f: Fn, a: number, b: number, options?: Options): Root;
  toms748(f: Fn, a: number, b: number, options?: Options): Root;
  chandrupatla(f: Fn, a: number, b: number, options?: Options): Root;
  itp(f: Fn, a: number, b: number, options?: Options): Root;
  ridders(f: Fn, a: number, b: number, options?: Options): Root;
  newton(f: FnD1, a: number, b: number, x0: number, options?: Options): Root;
  halley(f: FnD2, a: number, b: number, x0: number, options?: Options): Root;
  expandBracket(f: Fn, a: number, b: number, factor: number, maxSteps: number): Bracket;
}
/** Fills n residuals (or the row-major n*n Jacobian); null or false refuses the point. */
export type SystemFn = (x: number[]) => ArrayLike<number> | null | false;
export interface SystemOptions {
  fTol?: number;
  xTol?: number;
  maxEvals?: number;
  scale?: ArrayLike<number>;
  step?: ArrayLike<number>;
}
export interface SystemRoot {
  x: number[];
  f: number[];
  stop: 'residual' | 'step' | 'no_progress' | 'evaluation_limit';
  residual: number;
  condition: number;
  iterations: number;
  evaluations: number;
  jacobianEvaluations: number;
}
/** Roots as real parts and imaginary parts; a complex pair has the positive imaginary part first. */
export interface PolynomialRoots {
  re: number[];
  im: number[];
}
export interface PolynomialResult extends PolynomialRoots {
  /** The number of sweeps of the iteration. */
  sweeps: number;
}
export interface Roots {
  version: string;
  exports: WebAssembly.Exports;
  f64: Solvers;
  f32: Solvers;
  /** Roots of a x^2 + b x + c (a is not 0). */
  quadraticRoots(a: number, b: number, c: number): PolynomialRoots;
  /** Roots of a x^3 + b x^2 + c x + d (a is not 0); the real root is first. */
  cubicRoots(a: number, b: number, c: number, d: number): PolynomialRoots;
  /** All roots of the polynomial; the constant term is first; 2 to 129 coefficients. */
  polynomialRoots(coefficients: ArrayLike<number>, options?: { maxIter?: number }): PolynomialResult;
  /** For each root, the bound n |p(z) / p'(z)| of the distance to the nearest true root. */
  polynomialRootErrors(coefficients: ArrayLike<number>, re: ArrayLike<number>, im: ArrayLike<number>): number[];
  /** Length of the work memory for a polynomial of the degree: 3 (degree + 1). */
  polynomialRootsWorkLen(degree: number): number;
  /** Distinct real roots of an integer polynomial (constant term first, degree at most 30). Integers are BigInt or safe integer numbers; other numbers throw RootsError (INVALID_INPUT). OVERFLOW means the exact 128-bit arithmetic overflowed. */
  countRealRoots(c: ArrayLike<bigint | number>): number;
  countPositiveRoots(c: ArrayLike<bigint | number>): number;
  countNegativeRoots(c: ArrayLike<bigint | number>): number;
  /** Sign changes of the coefficients (Descartes' rule). */
  signChanges(c: ArrayLike<bigint | number>): number;
  /** Distinct real roots in (a, b], a = aNum / aDen, b = bNum / bDen. */
  countRealRootsIn(c: ArrayLike<bigint | number>, aNum: bigint | number, aDen: bigint | number, bNum: bigint | number, bDen: bigint | number): number;
  /** Coefficients num[i] / den[i]. */
  countRealRootsRational(num: ArrayLike<bigint | number>, den: ArrayLike<bigint | number>): number;
  countRealRootsInRational(num: ArrayLike<bigint | number>, den: ArrayLike<bigint | number>, aNum: bigint | number, aDen: bigint | number, bNum: bigint | number, bDen: bigint | number): number;
  hasMultipleRoot(c: ArrayLike<bigint | number>): boolean;
  /** B with |x| < B for every root x. */
  rootBound(c: ArrayLike<bigint | number>): number;
  /** One interval (lo, hi] for each distinct real root, rising. */
  isolateRealRoots(c: ArrayLike<bigint | number>): { lo: number; hi: number }[];
  refineRealRoots(c: ArrayLike<bigint | number>, intervals: { lo: number; hi: number }[], tolerance?: number): { root: number; width: number }[];
  realRoots(c: ArrayLike<bigint | number>): { root: number; width: number }[];
  /** Length of the work memory for n unknowns: 2 n^2 + 11 n, or 0 for n outside 1 to 50. */
  systemWorkLen(n: number): number;
  systemDefaults(): Required<Pick<SystemOptions, 'fTol' | 'xTol' | 'maxEvals'>>;
  solveSystem(f: SystemFn, x0: ArrayLike<number>, options?: SystemOptions): SystemRoot;
  solveSystemWithJacobian(f: SystemFn, jac: SystemFn, x0: ArrayLike<number>,
    options?: SystemOptions): SystemRoot;
}
export declare class RootsError extends Error {
  name: 'RootsError';
  status: number;
  code: string;
  partial: Root | PolynomialRoots | null;
  constructor(status: number, code: string, partial?: Root | PolynomialRoots | null);
}
/** File name of the module packaged next to roots.js. */
export declare const WASM_FILE: 'roots.wasm';
export interface LoadOptions {
  /** Auto uses simdSource when SIMD128 validates; off/on force the normal/candidate build. */
  simd?: 'auto' | 'off' | 'on';
  simdSource?: BufferSource | WebAssembly.Module;
}
/** With no argument, loads the packaged roots.wasm (readFile in Node, fetch in a browser). */
export declare function load(source?: BufferSource | WebAssembly.Module, options?: LoadOptions): Promise<Roots>;
