import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { load } from "../../wasm/js/roots.js";
import { setEngine } from "../src/engine.ts";
import {
  cubicRoots,
  polynomialRootErrors,
  polynomialRoots,
  polynomialRootsWorkLen,
  quadraticRoots,
} from "../src/functions.ts";

// The reference roots are read in place; the tolerance is the one of tests/polynomial.rs.
const EPS = 2 ** -52;
const reference = new URL("../../tests/fixtures_polynomial/polynomial_roots.tsv", import.meta.url);

interface Row {
  id: string;
  c: number[];
  want: number[][];
  kappa: number[];
  mult: number[];
}

const rows: Row[] = readFileSync(reference, "utf8")
  .split("\n")
  .filter((l) => l !== "" && !l.startsWith("#"))
  .slice(1)
  .map((line): Row => {
    const f = line.split("\t");
    const num = (s: string | undefined): number[] => (s ?? "").split(",").map(Number);
    return {
      id: f[0] ?? "",
      c: num(f[3]),
      want: (f[4] ?? "").split(";").map((p) => p.split(":").map(Number)),
      kappa: (f[5] ?? "").split(";").map(Number),
      mult: (f[6] ?? "").split(";").map(Number),
    };
  });

const wasm = process.env.RICEMATH_ROOTS_WASM;
assert.ok(wasm, "RICEMATH_ROOTS_WASM is not set");
setEngine(await load(readFileSync(wasm)));

function tolerance(row: Row, k: number): number {
  const n = row.c.length - 1;
  const kappa = row.kappa[k] ?? 1;
  const mult = row.mult[k] ?? 1;
  const w = row.want[k] ?? [0, 0];
  return 16 * (4 * n * EPS * kappa) ** (1 / mult) + 4 * EPS * Math.hypot(w[0] ?? 0, w[1] ?? 0);
}

// Matches each reference root to the nearest unused computed root.
function distances(row: Row, got: number[][]): number[] {
  const used = new Set<number>();
  return row.want.map(([wr, wi]): number => {
    let best = -1;
    let bd = Infinity;
    got.forEach((g, j) => {
      const d = Math.hypot((g[0] ?? 0) - (wr ?? 0), (g[1] ?? 0) - (wi ?? 0));
      if (!used.has(j) && d < bd) {
        best = j;
        bd = d;
      }
    });
    used.add(best);
    return bd;
  });
}

await test("POLYNOMIAL_ROOTS matches the reference rows", (): void => {
  assert.ok(rows.length > 10);
  for (const row of rows) {
    const got = polynomialRoots([row.c]);
    distances(row, got).forEach((d, k) => {
      assert.ok(d <= tolerance(row, k), `${row.id} root ${String(k)}`);
    });
  }
});

await test("QUADRATIC_ROOTS, CUBIC_ROOTS, the bounds and the work length", (): void => {
  assert.deepEqual(quadraticRoots(1, -3, 2), [
    [1, 0],
    [2, 0],
  ]);
  assert.equal(cubicRoots(1, -6, 11, -6).length, 3);
  const bounds = polynomialRootErrors(
    [[2, -3, 1]],
    [
      [1, 0],
      [2 + 1e-9, 0],
    ],
  );
  assert.equal(bounds[0]?.[0], 0);
  assert.ok((bounds[1]?.[0] ?? 0) > 1e-9);
  assert.equal(polynomialRootsWorkLen(4), 15);
});

await test("invalid input gives #NUM! and the module still works", (): void => {
  for (const run of [
    (): unknown => quadraticRoots(0, 1, 1),
    (): unknown => cubicRoots(0, 1, 1, 1),
    (): unknown => polynomialRoots([[1]]),
    (): unknown => polynomialRoots([[1, 0, 0]]),
    (): unknown => polynomialRoots([[1, Number.NaN, 1]]),
  ]) {
    assert.throws(run, /#NUM!|invalid input|NUM/);
  }
  assert.deepEqual(quadraticRoots(1, -3, 2)[0], [1, 0]);
});
