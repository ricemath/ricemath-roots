/** @typedef {{simd?: 'auto' | 'off' | 'on', simdSource?: BufferSource | WebAssembly.Module}} LoadOptions */
/** @typedef {{xtol?: number, rtol?: number, maxIter?: number}} Options */
/** @typedef {{root: number, value: number, lo: number, hi: number,
 * iterations: number, evaluations: number, stop: string}} Root */
/** @typedef {{lo: number, hi: number, fLo: number, fHi: number, evaluations: number}} Bracket */
/** @typedef {(x: number) => number} Fn */
/** @typedef {(x: number) => [number, number]} FnD1 */
/** @typedef {(x: number) => [number, number, number]} FnD2 */
/** @typedef {(f: Fn, a: number, b: number, options?: Options) => Root} Solver */
/** @typedef {Object} Solvers
 * @property {() => {xtol: number, rtol: number, maxIter: number}} defaults
 * @property {Solver} bisect
 * @property {Solver} brent
 * @property {Solver} toms748
 * @property {Solver} chandrupatla
 * @property {Solver} itp
 * @property {Solver} ridders
 * @property {(f: FnD1, a: number, b: number, x0: number, options?: Options) => Root} newton
 * @property {(f: FnD2, a: number, b: number, x0: number, options?: Options) => Root} halley
 * @property {(f: Fn, a: number, b: number, factor: number, maxSteps: number) => Bracket} expandBracket
 */
/** @typedef {{re: number[], im: number[]}} PolynomialRoots Roots as real and imaginary parts. */
/** @typedef {{re: number[], im: number[], sweeps: number}} PolynomialResult */
/** @typedef {(x: number[]) => ArrayLike<number> | null | false} SystemFn */
/** @typedef {{fTol?: number, xTol?: number, maxEvals?: number, scale?: ArrayLike<number>,
 * step?: ArrayLike<number>}} SystemOptions */
/** @typedef {{x: number[], f: number[], stop: string, residual: number, condition: number,
 * iterations: number, evaluations: number, jacobianEvaluations: number}} SystemRoot */
/** @typedef {{version: string, exports: WebAssembly.Exports, f64: Solvers, f32: Solvers,
 * quadraticRoots: (a: number, b: number, c: number) => PolynomialRoots,
 * cubicRoots: (a: number, b: number, c: number, d: number) => PolynomialRoots,
 * polynomialRoots: (coefficients: ArrayLike<number>, options?: {maxIter?: number}) => PolynomialResult,
 * polynomialRootErrors: (coefficients: ArrayLike<number>, re: ArrayLike<number>, im: ArrayLike<number>) => number[],
 * polynomialRootsWorkLen: (degree: number) => number,
 * systemWorkLen: (n: number) => number,
 * countRealRoots: (c: Ints) => number, countPositiveRoots: (c: Ints) => number,
 * countNegativeRoots: (c: Ints) => number, signChanges: (c: Ints) => number,
 * countRealRootsIn: (c: Ints, aNum: Int, aDen: Int, bNum: Int, bDen: Int) => number,
 * countRealRootsRational: (num: Ints, den: Ints) => number,
 * countRealRootsInRational: (num: Ints, den: Ints, aNum: Int, aDen: Int, bNum: Int, bDen: Int) => number,
 * hasMultipleRoot: (c: Ints) => boolean, rootBound: (c: Ints) => number,
 * isolateRealRoots: (c: Ints) => {lo: number, hi: number}[],
 * refineRealRoots: (c: Ints, intervals: {lo: number, hi: number}[], tolerance?: number) => {root: number, width: number}[],
 * realRoots: (c: Ints) => {root: number, width: number}[],
 * systemDefaults: () => {fTol: number, xTol: number, maxEvals: number},
 * solveSystem: (f: SystemFn, x0: ArrayLike<number>, options?: SystemOptions) => SystemRoot,
 * solveSystemWithJacobian: (f: SystemFn, jac: SystemFn, x0: ArrayLike<number>,
 * options?: SystemOptions) => SystemRoot}} Roots */

/** @typedef {bigint | number} Int A BigInt or a safe integer. */
/** @typedef {ArrayLike<Int>} Ints Integer coefficients, constant term first. */
/** @typedef {Fn | FnD1 | FnD2} Callback */
/** @typedef {{thrown: boolean, error: unknown}} CallFrame */
/** @typedef {(...args: (number | bigint)[]) => number} AbiFunction */
/** @typedef {WebAssembly.Exports & {
 * memory: WebAssembly.Memory,
 * rm_roots_wasm_status_name: AbiFunction,
 * rm_roots_wasm_version: AbiFunction
 * }} AbiExports */

/** Numeric ABI statuses. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, NO_SIGN_CHANGE: 1, NON_FINITE_VALUE: 2, INVALID_INPUT: 3,
  ITERATION_LIMIT: 4, NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7,
  OVERFLOW: 8, UNKNOWN_METHOD: 100,
});

/** A solver status, with a partial root when the iteration limit is reached. */
export class RootsError extends Error {
  /** @override */
  name = 'RootsError';
  /**
   * @param {number} status Numeric ABI status.
   * @param {string} code ABI status name.
   * @param {Root | null} [partial=null] Partial root for status 4.
   */
  constructor(status, code, partial = null) {
    super(`${code} (status ${status})`);
    this.status = status;
    this.code = code;
    this.partial = status === STATUS.ITERATION_LIMIT ? partial : null;
  }
}

/** File name of the module packaged next to this file. */
export const WASM_FILE = 'roots.wasm';

/**
 * Read the packaged module: readFile in Node, fetch in a browser.
 * @returns {Promise<BufferSource>} Module bytes.
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const host = /** @type {{process?: {versions?: {node?: string}}}} */ (globalThis);
  if (host.process?.versions?.node !== undefined) {
    // Specifiers in variables: browser bundlers and the type check need no Node types.
    const fsModule = 'node:fs/promises';
    const urlModule = 'node:url';
    const { readFile } = await import(fsModule);
    const { fileURLToPath } = await import(urlModule);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-supplied bytes or a compiled module; with no argument, the packaged module.
 * @param {BufferSource | WebAssembly.Module} [source] Module bytes or compiled module.
 * @param {LoadOptions} [options] Optional SIMD candidate and selection override.
 * @returns {Promise<Roots>} Independent wrapper and callback table.
 */
export async function load(source, options = {}) {
  const mode = options.simd ?? 'auto';
  if (!['auto', 'off', 'on'].includes(mode)) throw new TypeError('invalid simd option');
  if (mode === 'on' && options.simdSource === undefined) {
    throw new TypeError('simdSource is required to force SIMD128');
  }
  if (options.simdSource !== undefined && mode !== 'off') {
    // () -> (): i32.const 0, i8x16.splat, drop. Validation requires SIMD128.
    const supported = WebAssembly.validate(new Uint8Array([
      0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0,
      10, 9, 1, 7, 0, 65, 0, 253, 15, 26, 11,
    ]));
    if (mode === 'on' && !supported) throw new Error('SIMD128 is not supported');
    if (supported) source = options.simdSource;
  }
  if (source === undefined) source = await packagedBytes();
  /** @type {Map<number, Callback>} */
  const callbacks = new Map();
  let nextHandle = 1;
  /** @type {CallFrame} */
  let active;
  /** @type {AbiExports} */
  let exports;
  /** @param {number} handle @param {number} x @param {number} out */
  const rm_roots_host = (handle, x, out) => {
    try {
      if (active.thrown) {
        new Float64Array(exports.memory.buffer, out >>> 0, 3).fill(NaN);
        return;
      }
      const value = /** @type {Callback} */ (callbacks.get(handle >>> 0))(x);
      // Obtain the view after the callback, which may grow memory or nest a solve.
      const slots = new Float64Array(exports.memory.buffer, out >>> 0, 3);
      slots.fill(NaN);
      if (Array.isArray(value)) {
        for (let i = 0; i < Math.min(value.length, 3); i++) slots[i] = value[i];
      } else {
        slots[0] = value;
      }
    } catch (error) {
      if (!active.thrown) {
        active.thrown = true;
        active.error = error;
      }
      new Float64Array(exports.memory.buffer, out >>> 0, 3).fill(NaN);
    }
  };
  // Module input returns an Instance; byte input returns an instance/module pair.
  const instantiated = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(source, { env: { rm_roots_host } }));
  const instance = instantiated instanceof WebAssembly.Instance ? instantiated : instantiated.instance;
  exports = /** @type {AbiExports} */ (instance.exports);
  /** @param {number} pointer */
  const text = (pointer) => {
    const bytes = new Uint8Array(exports.memory.buffer);
    let end = pointer >>> 0;
    const start = end;
    while (bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(start, end));
  };
  const invalid = () => new RootsError(STATUS.INVALID_INPUT, 'invalid_input');
  /** @param {number} count */
  const checkCount = (count) => {
    if (!Number.isInteger(count) || count < 0 || count > 4294967295) throw invalid();
  };
  /**
   * @template {Root | Bracket} T
   * @param {Callback} f
   * @param {(handle: number) => number} call
   * @param {() => T} read
   * @returns {T}
   */
  const invoke = (f, call, read) => {
    while (callbacks.has(nextHandle)) nextHandle = nextHandle % 4294967295 + 1;
    const handle = nextHandle;
    nextHandle = nextHandle % 4294967295 + 1;
    callbacks.set(handle, f);
    const previous = active;
    /** @type {CallFrame} */
    const frame = { thrown: false, error: undefined };
    active = frame;
    try {
      const status = call(handle);
      if (frame.thrown) throw frame.error;
      if (status === STATUS.OK) return read();
      const partial = status === STATUS.ITERATION_LIMIT ? read() : null;
      throw new RootsError(status, text(exports.rm_roots_wasm_status_name(status)),
        /** @type {Root | null} */ (partial));
    } finally {
      callbacks.delete(handle);
      active = previous;
    }
  };
  /** @param {boolean} single @returns {Solvers} */
  const solvers = (single) => {
    const suffix = single ? '_f32' : '';
    /** @param {string} name @returns {AbiFunction} */
    const abi = (name) => /** @type {AbiFunction} */ (exports[`rm_roots_wasm_${name}${suffix}`]);
    const FloatArray = single ? Float32Array : Float64Array;
    const floatBytes = single ? 16 : 32;
    /** @param {number} pointer */
    const floats = (pointer) => new FloatArray(exports.memory.buffer, pointer, 4);
    const readRoot = () => {
      const pointer = abi('result_ptr')() >>> 0;
      const [root, value, lo, hi] = floats(pointer);
      const [iterations, evaluations] = new Uint32Array(exports.memory.buffer, pointer + floatBytes, 2);
      const [stop] = new Int32Array(exports.memory.buffer, pointer + floatBytes + 8, 1);
      return { root, value, lo, hi, iterations, evaluations,
        stop: ['none', 'exact_zero', 'tolerance', 'no_progress'][stop] };
    };
    const readBracket = () => {
      const pointer = abi('bracket_ptr')() >>> 0;
      const [lo, hi, fLo, fHi] = floats(pointer);
      const [evaluations] = new Uint32Array(exports.memory.buffer, pointer + floatBytes, 1);
      return { lo, hi, fLo, fHi, evaluations };
    };
    const defaults = () => ({
      xtol: abi('default_xtol')(), rtol: abi('default_rtol')(),
      maxIter: abi('default_max_iter')(),
    });
    /**
     * @param {number} method
     * @param {Callback} f
     * @param {number} a
     * @param {number} b
     * @param {number} x0
     * @param {Options} [options]
     * @returns {Root}
     */
    const solve = (method, f, a, b, x0, options = {}) => {
      if (options.maxIter !== undefined) checkCount(options.maxIter);
      const base = defaults();
      const { xtol = base.xtol, rtol = base.rtol, maxIter = base.maxIter } = options;
      return invoke(f, (handle) => abi('solve')(method, handle, a, b, x0, xtol, rtol, maxIter), readRoot);
    };
    return {
      defaults,
      bisect: (f, a, b, options) => solve(0, f, a, b, 0, options),
      brent: (f, a, b, options) => solve(1, f, a, b, 0, options),
      toms748: (f, a, b, options) => solve(2, f, a, b, 0, options),
      chandrupatla: (f, a, b, options) => solve(3, f, a, b, 0, options),
      itp: (f, a, b, options) => solve(4, f, a, b, 0, options),
      ridders: (f, a, b, options) => solve(5, f, a, b, 0, options),
      newton: (f, a, b, x0, options) => solve(6, f, a, b, x0, options),
      halley: (f, a, b, x0, options) => solve(7, f, a, b, x0, options),
      expandBracket: (f, a, b, factor, maxSteps) => {
        checkCount(maxSteps);
        return invoke(f, (handle) => abi('expand')(handle, a, b, factor, maxSteps), readBracket);
      },
    };
  };
  /**
   * Solves a system of n equations in n unknowns (1 to 50). The result has x, f, stop and the
   * counters. A callback that returns null or false refuses the point; a callback that throws
   * ends the run and the error is thrown here after the C call has returned.
   * @param {boolean} withJacobian
   * @param {SystemFn} f
   * @param {SystemFn | null} jac
   * @param {ArrayLike<number>} x0
   * @param {SystemOptions} options
   * @returns {SystemRoot}
   */
  const solveSystemWith = (withJacobian, f, jac, x0, options = {}) => {
    const n = x0 === null || x0 === undefined ? 0 : x0.length;
    if (!Number.isInteger(n) || n < 1 || n > 50) throw invalid();
    const { scale, step, maxEvals } = options;
    if (maxEvals !== undefined) checkCount(maxEvals);
    for (const list of [scale, step]) {
      if (list !== undefined && list.length !== n) throw invalid();
    }
    const ptr = /** @type {(i: number) => number} */ (
      /** @type {unknown} */ (exports.rm_roots_wasm_system_ptr));
    const view = (/** @type {number} */ i, /** @type {number} */ count) =>
      new Float64Array(exports.memory.buffer, ptr(i) >>> 0, count);
    view(0, n).set(Array.from(x0));
    if (scale !== undefined) view(2, n).set(Array.from(scale));
    if (step !== undefined) view(3, n).set(Array.from(step));
    const systemCallback = (/** @type {number} */ kind) => {
      const fn = kind === 1 ? jac : f;
      const value = /** @type {SystemFn} */ (fn)(Array.from(view(4, n)));
      if (value === null || value === undefined || value === false) return 0;
      const need = kind === 1 ? n * n : n;
      if (typeof value !== 'object' || value.length !== need) {
        throw new RangeError(`the system callback must return ${need} numbers`);
      }
      view(5, need).set(Array.from(value, Number));
      return 1;
    };
    const call = (/** @type {number} */ handle) => /** @type {(...a: number[]) => number} */ (
      /** @type {unknown} */ (exports.rm_roots_wasm_system_solve))(
      withJacobian ? 1 : 0, handle, n,
      options.fTol ?? /** @type {() => number} */ (
        /** @type {unknown} */ (exports.rm_roots_wasm_system_default_f_tol))(),
      options.xTol ?? /** @type {() => number} */ (
        /** @type {unknown} */ (exports.rm_roots_wasm_system_default_x_tol))(),
      maxEvals ?? /** @type {() => number} */ (
        /** @type {unknown} */ (exports.rm_roots_wasm_system_default_max_evals))(),
      scale === undefined ? 0 : 1, step === undefined ? 0 : 1);
    const read = () => {
      const base = ptr(6) >>> 0;
      const [residual, condition] = new Float64Array(exports.memory.buffer, base, 2);
      const [iterations, evaluations, jacobianEvaluations] =
        new Uint32Array(exports.memory.buffer, base + 16, 3);
      const [stop] = new Int32Array(exports.memory.buffer, base + 28, 1);
      return { x: Array.from(view(0, n)), f: Array.from(view(1, n)),
        stop: ['none', 'residual', 'step', 'no_progress', 'evaluation_limit'][stop],
        residual, condition, iterations, evaluations, jacobianEvaluations };
    };
    return /** @type {SystemRoot} */ (/** @type {unknown} */ (
      invoke(/** @type {Callback} */ (/** @type {unknown} */ (systemCallback)), call,
        /** @type {() => Root} */ (/** @type {unknown} */ (read)))));
  };
  const systemDefaults = () => ({
    fTol: /** @type {() => number} */ (
      /** @type {unknown} */ (exports.rm_roots_wasm_system_default_f_tol))(),
    xTol: /** @type {() => number} */ (
      /** @type {unknown} */ (exports.rm_roots_wasm_system_default_x_tol))(),
    maxEvals: /** @type {() => number} */ (
      /** @type {unknown} */ (exports.rm_roots_wasm_system_default_max_evals))(),
  });
  /** @param {string} name @returns {AbiFunction} */
  const poly = (name) => /** @type {AbiFunction} */ (
    /** @type {unknown} */ (exports[`rm_roots_wasm_${name}`]));
  const polyView = (/** @type {number} */ i, /** @type {number} */ count) =>
    new Float64Array(exports.memory.buffer, poly('poly_ptr')(i) >>> 0, count);
  const polyRead = (/** @type {number} */ count) =>
    ({ re: Array.from(polyView(1, count)), im: Array.from(polyView(2, count)) });
  /** Throws RootsError for a status other than OK; status 4 carries the partial roots. */
  const polyCheck = (/** @type {number} */ status, /** @type {number} */ count) => {
    if (status === STATUS.OK) return;
    const partial = status === STATUS.ITERATION_LIMIT ? polyRead(count) : null;
    throw new RootsError(status, text(exports.rm_roots_wasm_status_name(status)),
      /** @type {Root | null} */ (/** @type {unknown} */ (partial)));
  };
  const maxDegree = () => poly('poly_max_degree')();
  const checkList = (/** @type {ArrayLike<number>} */ list, /** @type {number} */ least) => {
    if (list === null || list === undefined || !Number.isInteger(list.length)
      || list.length < least || list.length > maxDegree() + 1) throw invalid();
  };
  /** @param {ArrayLike<number>} list */
  const putList = (list) => polyView(0, list.length).set(Array.from(list, Number));
  /** @param {ArrayLike<number>} coefficients @param {{maxIter?: number}} [options] */
  const polynomialRoots = (coefficients, options = {}) => {
    checkList(coefficients, 2);
    const maxIter = options.maxIter ?? 100;
    checkCount(maxIter);
    putList(coefficients);
    const n = coefficients.length - 1;
    polyCheck(poly('polynomial_roots')(coefficients.length, maxIter), n);
    const sweeps = new Uint32Array(exports.memory.buffer, poly('poly_ptr')(4) >>> 0, 1)[0];
    return { ...polyRead(n), sweeps };
  };
  /** @param {ArrayLike<number>} coefficients @param {ArrayLike<number>} re @param {ArrayLike<number>} im */
  const polynomialRootErrors = (coefficients, re, im) => {
    checkList(coefficients, 2);
    const n = coefficients.length - 1;
    if (re.length !== n || im.length !== n) throw invalid();
    putList(coefficients);
    polyView(1, n).set(Array.from(re, Number));
    polyView(2, n).set(Array.from(im, Number));
    polyCheck(poly('polynomial_errors')(coefficients.length), n);
    return Array.from(polyView(3, n));
  };
  // Real root count and isolation (module `sturm`). Integers: BigInt or safe integer numbers.
  const sturm = (/** @type {string} */ name) => /** @type {AbiFunction} */ (
    /** @type {unknown} */ (exports[`rm_roots_wasm_sturm_${name}`]));
  const sturmPtr = (/** @type {number} */ which) => sturm('ptr')(which) >>> 0;
  /** @param {unknown} v @returns {bigint} */
  const wholeNumber = (v) => {
    if (typeof v === 'bigint') {
      if (BigInt.asIntN(64, v) !== v) throw invalid();
      return v;
    }
    if (typeof v !== 'number' || !Number.isSafeInteger(v)) throw invalid();
    return BigInt(v);
  };
  /** @param {unknown} list @param {number} which @returns {number} */
  const putInts = (list, which) => {
    const array = /** @type {ArrayLike<unknown>} */ (list);
    if (array === null || array === undefined || !Number.isInteger(array.length)
      || array.length > 31) throw invalid();
    const view = new BigInt64Array(exports.memory.buffer, sturmPtr(which), 31);
    const values = Array.from(array, wholeNumber);
    view.set(values);
    return values.length;
  };
  const sturmCheck = (/** @type {number} */ status) => {
    if (status !== STATUS.OK) {
      throw new RootsError(status, text(exports.rm_roots_wasm_status_name(status)), null);
    }
  };
  const sturmCount = () => new Uint32Array(exports.memory.buffer, sturmPtr(4), 1)[0];
  const sturmCall = (/** @type {number} */ op, /** @type {ArrayLike<number | bigint>} */ c,
    /** @type {ArrayLike<number | bigint> | null} */ den,
    /** @type {unknown[]} */ ends) => {
    const n = putInts(c, 0);
    if (den !== null && putInts(den, 1) !== n) throw invalid();
    const [an = 0n, ad = 1n, bn = 0n, bd = 1n] = ends.map(wholeNumber);
    sturmCheck(sturm('count')(op, n, an, ad, bn, bd));
    return sturmCount();
  };
  const sturmPairs = (/** @type {number} */ count) =>
    new Float64Array(exports.memory.buffer, sturmPtr(2), 2 * count);
  const readIntervals = () => {
    const count = sturmCount();
    const pairs = sturmPairs(count);
    return Array.from({ length: count }, (_, i) => ({ lo: pairs[2 * i], hi: pairs[2 * i + 1] }));
  };
  const readRefined = () => {
    const count = sturmCount();
    const v = new Float64Array(exports.memory.buffer, sturmPtr(3), 2 * count);
    return Array.from({ length: count }, (_, i) => ({ root: v[2 * i], width: v[2 * i + 1] }));
  };
  /** @param {ArrayLike<number | bigint>} c */
  const isolateRealRoots = (c) => {
    sturmCheck(sturm('isolate')(putInts(c, 0)));
    return readIntervals();
  };
  /** @param {ArrayLike<number | bigint>} c @param {{lo: number, hi: number}[]} intervals @param {number} [tolerance] */
  const refineRealRoots = (c, intervals, tolerance = 0) => {
    if (!Array.isArray(intervals) || intervals.length > 30
      || typeof tolerance !== 'number') throw invalid();
    const n = putInts(c, 0);
    const pairs = new Float64Array(exports.memory.buffer, sturmPtr(2), 60);
    intervals.forEach(({ lo, hi }, i) => {
      if (typeof lo !== 'number' || typeof hi !== 'number') throw invalid();
      pairs[2 * i] = lo;
      pairs[2 * i + 1] = hi;
    });
    sturmCheck(sturm('refine')(n, intervals.length, tolerance));
    return readRefined();
  };
  return { version: text(exports.rm_roots_wasm_version()), exports,
    countRealRoots: (c) => sturmCall(0, c, null, []),
    countPositiveRoots: (c) => sturmCall(1, c, null, []),
    countNegativeRoots: (c) => sturmCall(2, c, null, []),
    signChanges: (c) => sturmCall(3, c, null, []),
    countRealRootsIn: (c, aNum, aDen, bNum, bDen) => sturmCall(4, c, null, [aNum, aDen, bNum, bDen]),
    countRealRootsRational: (num, den) => sturmCall(5, num, den, []),
    countRealRootsInRational: (num, den, aNum, aDen, bNum, bDen) =>
      sturmCall(6, num, den, [aNum, aDen, bNum, bDen]),
    hasMultipleRoot: (c) => {
      sturmCheck(sturm('has_multiple_root')(putInts(c, 0)));
      return new Int32Array(exports.memory.buffer, sturmPtr(6), 1)[0] !== 0;
    },
    rootBound: (c) => {
      sturmCheck(sturm('root_bound')(putInts(c, 0)));
      return new Float64Array(exports.memory.buffer, sturmPtr(5), 1)[0];
    },
    isolateRealRoots, refineRealRoots,
    realRoots: (c) => {
      sturmCheck(sturm('real_roots')(putInts(c, 0)));
      return readRefined();
    },
    quadraticRoots: (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ c) => {
      polyCheck(poly('quadratic')(a, b, c), 2);
      return polyRead(2);
    },
    cubicRoots: (/** @type {number} */ a, /** @type {number} */ b,
      /** @type {number} */ c, /** @type {number} */ d) => {
      polyCheck(poly('cubic')(a, b, c, d), 3);
      return polyRead(3);
    },
    polynomialRoots, polynomialRootErrors,
    polynomialRootsWorkLen: (/** @type {number} */ degree) => {
      if (!Number.isInteger(degree) || degree < 1 || degree > 4294967294) throw invalid();
      return poly('polynomial_work_len')(degree);
    },
    f64: solvers(false), f32: solvers(true),
    systemWorkLen: (/** @type {number} */ n) => /** @type {(n: number) => number} */ (
      /** @type {unknown} */ (exports.rm_roots_wasm_system_work_len))(n),
    systemDefaults,
    solveSystem: (f, x0, options) => solveSystemWith(false, f, null, x0, options),
    solveSystemWithJacobian: (f, jac, x0, options) => solveSystemWith(true, f, jac, x0, options) };
}
