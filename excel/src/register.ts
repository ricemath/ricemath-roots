import { load } from "../../wasm/js/roots.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import {
  countNegativeRoots,
  countPositiveRoots,
  countRealRoots,
  countRealRootsIn,
  countRealRootsInRational,
  countRealRootsRational,
  cubicRoots,
  hasMultipleRoot,
  isolateRealRoots,
  polynomialRootErrors,
  polynomialRoots,
  polynomialRootsWorkLen,
  quadraticRoots,
  realRoots,
  refineRealRoots,
  rootBound,
  signChanges,
} from "./functions.ts";

declare const Office: { onReady(callback: () => void): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: Record<"invalidNumber" | "notAvailable" | "invalidValue", string>;
};

type CustomFunction = (...args: never[]) => unknown;

/** Every function id of functions.json, with its implementation. */
export const FUNCTION_MAP: Readonly<Record<string, CustomFunction>> = {
  QUADRATIC_ROOTS: quadraticRoots,
  CUBIC_ROOTS: cubicRoots,
  POLYNOMIAL_ROOTS: polynomialRoots,
  POLYNOMIAL_ROOT_ERRORS: polynomialRootErrors,
  POLYNOMIAL_ROOTS_WORK_LEN: polynomialRootsWorkLen,
  COUNT_REAL_ROOTS: countRealRoots,
  COUNT_POSITIVE_ROOTS: countPositiveRoots,
  COUNT_NEGATIVE_ROOTS: countNegativeRoots,
  SIGN_CHANGES: signChanges,
  COUNT_REAL_ROOTS_IN: countRealRootsIn,
  COUNT_REAL_ROOTS_RATIONAL: countRealRootsRational,
  COUNT_REAL_ROOTS_IN_RATIONAL: countRealRootsInRational,
  HAS_MULTIPLE_ROOT: hasMultipleRoot,
  ROOT_BOUND: rootBound,
  ISOLATE_REAL_ROOTS: isolateRealRoots,
  REFINE_REAL_ROOTS: refineRealRoots,
  REAL_ROOTS: realRoots,
};

const CODES: Readonly<Record<ExcelErrorCode, "invalidNumber" | "notAvailable" | "invalidValue">> = {
  "#NUM!": "invalidNumber",
  "#N/A": "notAvailable",
  "#VALUE!": "invalidValue",
};

/** Loads the wasm engine and registers the custom functions with Office. */
export async function start(): Promise<void> {
  const response = await fetch(new URL("./ricemath_roots_wasm.wasm", import.meta.url));
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory(
    (code, message) => new CustomFunctions.Error(CustomFunctions.ErrorCode[CODES[code]], message),
  );
  for (const [id, fn] of Object.entries(FUNCTION_MAP)) {
    CustomFunctions.associate(id, fn);
  }
}

if (typeof Office !== "undefined") {
  Office.onReady(() => {
    void start();
  });
}
