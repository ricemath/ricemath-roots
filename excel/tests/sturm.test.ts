import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { load } from "../../wasm/js/roots.js";
import { setEngine } from "../src/engine.ts";
import {
  countNegativeRoots,
  countPositiveRoots,
  countRealRoots,
  countRealRootsIn,
  countRealRootsInRational,
  countRealRootsRational,
  hasMultipleRoot,
  isolateRealRoots,
  realRoots,
  refineRealRoots,
  rootBound,
  signChanges,
} from "../src/functions.ts";

// The reference rows are read in place; the rules are the ones of tests/sturm.rs.
const EPS = 2 ** -52;
const reference = new URL("../../tests/fixtures_sturm/sturm.tsv", import.meta.url);

interface Interval {
  iv: [number, number, number, number];
  n: number;
}
interface Row {
  id: string;
  c: number[];
  count: number;
  roots: number[];
  ivs: Interval[];
  well: boolean;
}

const rows: Row[] = readFileSync(reference, "utf8")
  .split("\n")
  .filter((l) => l !== "" && !l.startsWith("#"))
  .slice(1)
  .map((line): Row => {
    const f = line.split("\t");
    const ends = (s: string): [number, number] => {
      const [n, d] = s.split("/").map(Number);
      return [n ?? 0, d ?? 1];
    };
    return {
      id: f[0] ?? "",
      c: (f[2] ?? "").split(",").map(Number),
      count: Number(f[3]),
      roots: (f[4] ?? "")
        .split(";")
        .filter((s) => s !== "")
        .map(Number),
      ivs: (f[5] ?? "").split(";").map((s): Interval => {
        const [pair, n] = s.split(":");
        const [a, b] = (pair ?? "").split(",");
        return { iv: [...ends(a ?? ""), ...ends(b ?? "")], n: Number(n) };
      }),
      well: f[6] === "1",
    };
  });

const wasm = process.env.RICEMATH_ROOTS_WASM;
assert.ok(wasm, "RICEMATH_ROOTS_WASM is not set");
setEngine(await load(readFileSync(wasm)));

function overflowOr<T>(fn: () => T): T | null {
  try {
    return fn();
  } catch (e) {
    if (e instanceof Error && e.message.includes("roots error (overflow)")) {
      return null;
    }
    throw e;
  }
}

await test("hand cases of the exact count functions", (): void => {
  assert.equal(countRealRoots([[1, -3, 0, 1]]), 3);
  assert.equal(countRealRoots([[1], [-3], [0], [1]]), 3);
  assert.equal(countPositiveRoots([[1, -3, 0, 1]]), 2);
  assert.equal(countNegativeRoots([[1, -3, 0, 1]]), 1);
  assert.equal(countRealRootsIn([[-2, 0, 1]], 0, 1, 2, 1), 1);
  assert.equal(countRealRootsRational([[-1, 0, 1]], [[4, 1, 1]]), 2);
  assert.equal(countRealRootsInRational([[-1, 0, 1]], [[4, 1, 1]], 0, 1, 1, 1), 1);
  assert.equal(hasMultipleRoot([[2, -3, 0, 1]]), true);
  assert.equal(hasMultipleRoot([[1, -3, 0, 1]]), false);
  assert.equal(signChanges([[1, -3, 0, 1]]), 2);
  assert.equal(rootBound([[1, -3, 0, 1]]), 4);
  assert.deepEqual(
    realRoots([[-3, 10, -9, 2]]).map((r) => r[0]),
    [0.5, 1, 3],
  );
  assert.deepEqual(
    realRoots([[6, -5, 1]]).map((r) => r[0]),
    [2, 3],
  );
});

await test("the counts of the reference rows are exact or overflow", (): void => {
  let exact = 0;
  for (const r of rows) {
    const n = overflowOr(() => countRealRoots([r.c]));
    if (n !== null) {
      assert.equal(n, r.count, r.id);
      exact += 1;
    }
    for (const { iv, n: want } of r.ivs) {
      const got = overflowOr(() => countRealRootsIn([r.c], ...iv));
      if (got !== null) {
        assert.equal(got, want, `${r.id} ${iv.join(",")}`);
      }
    }
  }
  assert.ok(exact >= 80, `only ${String(exact)} exact counts`);
});

await test("the isolation and the roots of the reference rows", (): void => {
  let done = 0;
  for (const r of rows) {
    if (r.count === 0) {
      continue;
    }
    const iv = overflowOr(() => isolateRealRoots([r.c]));
    if (iv === null) {
      continue;
    }
    done += 1;
    assert.equal(iv.length, r.count, r.id);
    const out = realRoots([r.c]);
    assert.equal(out.length, iv.length);
    r.roots.forEach((x, k) => {
      const sep = Math.min(Infinity, ...r.roots.filter((y) => y !== x).map((y) => Math.abs(y - x)));
      if (!r.well || sep < 1) {
        return;
      }
      const ulp = Math.max(EPS * Math.abs(x), 1e-300);
      assert.ok(Math.abs((out[k]?.[0] ?? Infinity) - x) <= 4 * ulp, `${r.id} root ${String(k)}`);
    });
  }
  assert.ok(done >= 40, `only ${String(done)} rows isolated`);
});

await test("REFINE_REAL_ROOTS takes the intervals of ISOLATE_REAL_ROOTS", (): void => {
  const iv = isolateRealRoots([[-2, 0, 1]]);
  const out = refineRealRoots([[-2, 0, 1]], iv, 1e-3);
  assert.ok(Math.abs((out[1]?.[0] ?? 0) - Math.SQRT2) <= 1e-3);
});

await test("invalid input gives #NUM!, no root gives #N/A, overflow gives #VALUE!", (): void => {
  for (const run of [
    (): unknown => countRealRoots([[0, 0, 0]]),
    (): unknown => countRealRoots([[1.5, 1]]),
    (): unknown => countRealRoots([[1, Number.NaN]]),
    (): unknown => countRealRootsIn([[-2, 0, 1]], 2, 1, 1, 1),
    (): unknown => countRealRootsIn([[-2, 0, 1]], 0, 0, 1, 1),
    (): unknown => countRealRootsRational([[1, 1]], [[1]]),
    (): unknown => refineRealRoots([[-2, 0, 1]], [[0, 2]], -1),
  ]) {
    assert.throws(run, /#NUM!/);
  }
  assert.throws(() => realRoots([[1, 0, 1]]), /#N\/A/);
  const p = new Array<number>(31).fill(0);
  p[30] = 1;
  p[0] = -1;
  assert.throws(() => countRealRootsIn([p], 0, 1, 2 ** 52, 1), /#VALUE!/);
  assert.equal(countRealRoots([[1, -3, 0, 1]]), 3);
});
