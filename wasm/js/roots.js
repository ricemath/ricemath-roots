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
/** @typedef {{version: string, exports: WebAssembly.Exports, f64: Solvers, f32: Solvers}} Roots */

/** @typedef {Fn | FnD1 | FnD2} Callback */
/** @typedef {{thrown: boolean, error: unknown}} CallFrame */
/** @typedef {(...args: number[]) => number} AbiFunction */
/** @typedef {WebAssembly.Exports & {
 * memory: WebAssembly.Memory,
 * rm_roots_wasm_status_name: AbiFunction,
 * rm_roots_wasm_version: AbiFunction
 * }} AbiExports */

/** Numeric ABI statuses. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, NO_SIGN_CHANGE: 1, NON_FINITE_VALUE: 2, INVALID_INPUT: 3,
  ITERATION_LIMIT: 4, NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7,
  UNKNOWN_METHOD: 100,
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
  return { version: text(exports.rm_roots_wasm_version()), exports,
    f64: solvers(false), f32: solvers(true) };
}
