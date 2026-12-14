import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/roots.js";
import type { Fn, Root } from "../../wasm/js/roots.d.ts";
import { call, engine, setEngine } from "../src/engine.ts";

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <module.wasm>");
}
setEngine(await load(readFileSync(path)));

const square: Fn = (x) => x * x - 2;
const rows: [string, () => Root][] = [
  ["=ROOTS.BISECT(0, 2)", () => engine().f64.bisect(square, 0, 2)],
  ["=ROOTS.BRENT(0, 2)", () => engine().f64.brent(square, 0, 2)],
  ["=ROOTS.TOMS748(0, 2)", () => engine().f64.toms748(square, 0, 2)],
  ["=ROOTS.NEWTON(0, 2, 1)", () => engine().f64.newton((x) => [x * x - 2, 2 * x], 0, 2, 1)],
  ["=ROOTS.HALLEY(0, 2, 1)", () => engine().f64.halley((x) => [x * x - 2, 2 * x, 2], 0, 2, 1)],
  ["=ROOTS.BRENT(2, 3)", () => engine().f64.brent(square, 2, 3)],
  ["=ROOTS.BISECT(0, 2, 1)", () => engine().f64.bisect(square, 0, 2, { maxIter: 1 })],
];

console.log("formula | cell");
for (const [formula, run] of rows) {
  let cell: string;
  try {
    cell = call(run).root.toPrecision(12);
  } catch (e) {
    cell = e instanceof Error ? e.message : String(e);
  }
  console.log(`${formula} | ${cell}`);
}
