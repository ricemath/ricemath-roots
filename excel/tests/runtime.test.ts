import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { call, engine } from "../src/engine.ts";
import { FUNCTION_MAP, start } from "../src/register.ts";

await test("Office startup maps solver errors through CustomFunctions.ErrorCode", async (t): Promise<void> => {
  // Given the Office runtime and the wasm module, When startup finishes and a
  // solver rejects its input, Then the error uses the Office namespace's code.
  const path = process.env.RICEMATH_ROOTS_WASM;
  assert.ok(path, "RICEMATH_ROOTS_WASM is not set");
  const bytes = await readFile(path);
  class OfficeError extends Error {
    readonly code: string;
    constructor(code: string, message?: string) {
      super(message);
      this.code = code;
    }
  }
  const associations = new Map<string, unknown>();
  const previous = Object.getOwnPropertyDescriptor(globalThis, "CustomFunctions");
  Object.defineProperty(globalThis, "CustomFunctions", {
    configurable: true,
    value: {
      Error: OfficeError,
      ErrorCode: { invalidNumber: "InvalidNumber", invalidValue: "InvalidValue" },
      associate: (id: string, fn: unknown): void => {
        associations.set(id, fn);
      },
    },
  });
  t.after((): void => {
    if (previous) Object.defineProperty(globalThis, "CustomFunctions", previous);
    else Reflect.deleteProperty(globalThis, "CustomFunctions");
  });
  t.mock.method(globalThis, "fetch", (): Promise<Response> => Promise.resolve(new Response(bytes)));
  await start();
  assert.deepEqual(Object.fromEntries(associations), FUNCTION_MAP);
  assert.throws(
    () => call(() => engine().f64.bisect((x: number): number => x, 0, 1, { xtol: -1 })),
    (error: unknown): boolean => error instanceof OfficeError && error.code === "InvalidNumber",
  );
  assert.throws(
    () => call(() => engine().f64.bisect((): number => NaN, 0, 1)),
    (error: unknown): boolean => error instanceof OfficeError && error.code === "InvalidValue",
  );
});
