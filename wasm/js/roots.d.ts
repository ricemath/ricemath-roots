export declare const STATUS: Readonly<{
  OK: 0;
  NO_SIGN_CHANGE: 1;
  NON_FINITE_VALUE: 2;
  INVALID_INPUT: 3;
  ITERATION_LIMIT: 4;
  NULL_POINTER: 5;
  PANIC: 6;
  UNKNOWN_ERROR: 7;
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
export interface Roots {
  version: string;
  exports: WebAssembly.Exports;
  f64: Solvers;
  f32: Solvers;
}
export declare class RootsError extends Error {
  name: 'RootsError';
  status: number;
  code: string;
  partial: Root | null;
  constructor(status: number, code: string, partial?: Root | null);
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
