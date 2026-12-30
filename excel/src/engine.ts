import type { Roots } from "../../wasm/js/roots.d.ts";

/** Excel error codes of the custom functions. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

// Status numbers of the wrapper's frozen STATUS table.
const NO_SIGN_CHANGE = 1;
const INVALID_INPUT = 3;

let current: Roots | undefined;
let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Sets the loaded wasm wrapper. */
export function setEngine(roots: Roots): void {
  current = roots;
}

/** Returns the wrapper; throws before `setEngine`. */
export function engine(): Roots {
  if (current === undefined) {
    throw new Error("engine is not set: call setEngine first");
  }
  return current;
}

/** Sets the factory of Excel errors (part 2 passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** Throws an Excel error with the factory of `setErrorFactory`. */
export function fail(code: ExcelErrorCode, message: string): never {
  throw makeError(code, message);
}

function isRootsError(e: unknown): e is { name: "RootsError"; code: string; status: number } {
  return e instanceof Error && e.name === "RootsError";
}

/** Runs `fn`; maps a `RootsError` to an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (e) {
    if (!isRootsError(e)) {
      throw e;
    }
    if (e.status === INVALID_INPUT || e.status === NO_SIGN_CHANGE) {
      throw makeError("#NUM!", `invalid input (${e.code})`);
    }
    throw makeError("#VALUE!", `roots error (${e.code})`);
  }
}
