// Given both builds, forced selection must preserve every field in both precisions.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import { load, RootsError } from '../js/roots.js';

const normal = readFileSync('target/wasm/pilot-normal-default.wasm');
const simdSource = readFileSync('target/wasm/pilot-simd128-default.wasm');

test('forced normal and SIMD128 builds return equal bits, errors and partial results', async () => {
  const a = await load(normal, { simdSource, simd: 'off' });
  const b = await load(normal, { simdSource, simd: 'on' });
  const result = call => {
    try { return call(); }
    catch (error) {
      if (!(error instanceof RootsError)) throw error;
      return { status: error.status, code: error.code, partial: error.partial };
    }
  };
  for (const type of ['f64', 'f32']) {
    for (const method of ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley']) {
      for (const options of [undefined, { maxIter: 1 }, { xtol: -1 }]) {
        for (const ends of [[0, 3], [3, 0], [-3, -1]]) {
          const args = method === 'newton' || method === 'halley'
            ? [x => [x * x * x - 2, 3 * x * x, 6 * x], ...ends, 1, options]
            : [x => x * x * x - 2, ...ends, options];
          assert.deepEqual(result(() => a[type][method](...args)), result(() => b[type][method](...args)), `${type}.${method}`);
        }
      }
    }
    assert.deepEqual(a[type].expandBracket(x => x * x - 2, 0, 1, 2, 60), b[type].expandBracket(x => x * x - 2, 0, 1, 2, 60));
  }
});
