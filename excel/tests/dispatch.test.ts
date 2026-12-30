import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, RootsError } from "../../wasm/js/roots.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { MISSING_FROM_WRAPPER } from "../src/functions.ts";

async function wrapper(): ReturnType<typeof load> {
  const path = process.env.RICEMATH_ROOTS_WASM;
  assert.ok(path, "RICEMATH_ROOTS_WASM is not set");
  return load(await readFile(path));
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions of this row: the wrapper f64 side has none to bind", async (): Promise<void> => {
  const roots = await wrapper();
  // attach_derivative takes a Dual and has no wasm export (wasm/js/README.md).
  assert.deepEqual([...MISSING_FROM_WRAPPER], ["attach_derivative"]);
  for (const name of MISSING_FROM_WRAPPER) {
    assert.equal(name in roots.f64, false, `${name} now exists: bind it`);
  }
});

await test("invalid input maps to #NUM! naming the input", async (): Promise<void> => {
  setEngine(await wrapper());
  const f64 = engine().f64;
  assert.throws(
    () => call(() => f64.bisect((x: number): number => x, 0, 1, { xtol: -1 })),
    /#NUM! invalid input \(invalid_input\)/,
  );
});

await test("other exceptions pass", (): void => {
  assert.throws(
    () =>
      call((): never => {
        throw new TypeError("x");
      }),
    TypeError,
  );
  assert.ok(RootsError.name);
});

await test("the systems of equations have no Excel form, and the document says why", async (): Promise<void> => {
  const roots = await wrapper();
  // The wrapper has them; a cell cannot hold the callbacks that they need.
  assert.equal(typeof roots.solveSystem, "function");
  assert.equal(typeof roots.solveSystemWithJacobian, "function");
  const doc = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
  assert.match(doc, /### `solve_system` and `solve_system_with_jacobian`\n\nNot in Excel\./);
  assert.match(doc, /A cell cannot hold such a function/);
});
