// Generated fixture inputs are read, never copied into a test.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import { load, RootsError } from '../js/roots.js';

const source = readFileSync('target/wasm/pilot-normal-catalog.wasm');
const simdSource = readFileSync('target/wasm/pilot-simd128-catalog.wasm');
const indices = new Map(readFileSync('target/wasm/catalog_results.tsv', 'utf8')
  .split('\n').filter(line => line.startsWith('P\t'))
  .map(line => { const p = line.split('\t'); return [p[2], Number(p[1])]; }));

// Given every generated fixture, when replayed through forced builds, then every result bit agrees.
test('both builds replay all generated f64 and f32 fixtures with equal bits', async () => {
  const normal = await load(source, { simdSource, simd: 'off' });
  const simd = await load(source, { simdSource, simd: 'on' });
  const run = (roots, type, method, row) => {
    const ex = roots.exports;
    const derivatives = method === 'newton' || method === 'halley';
    const callback = x => {
      assert.equal(ex.rm_roots_wasm_catalog_eval(indices.get(row.id), x), 0);
      const values = new Float64Array(ex.memory.buffer, ex.rm_roots_wasm_catalog_out_ptr(), 3);
      return derivatives ? Array.from(values) : values[0];
    };
    const args = [callback, Number(row.a), Number(row.b)];
    if (derivatives) args.push(Number(row.x0));
    try { return roots[type][method](...args); }
    catch (error) {
      if (!(error instanceof RootsError)) throw error;
      return { status: error.status, partial: error.partial };
    }
  };
  let rows = 0, calls = 0;
  for (const [type, file] of [['f64', 'problems.tsv'], ['f32', 'problems_f32.tsv']]) {
    const lines = readFileSync(`tests/fixtures/${file}`, 'utf8').trimEnd().split('\n').filter(l => !l.startsWith('#'));
    const names = lines.shift().split('\t');
    for (const line of lines) {
      const fields = line.split('\t');
      const row = Object.fromEntries(names.map((name, i) => [name, fields[i]]));
      assert.ok(indices.has(row.id), `catalog has ${row.id}`);
      rows++;
      for (const method of ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley']) {
        if ((method === 'newton' || method === 'halley') && row.x0 === '-') continue;
        assert.deepEqual(run(normal, type, method, row), run(simd, type, method, row), `${type} ${row.id} ${method}`);
        calls++;
      }
    }
  }
  assert.equal(rows, 397);
  console.log(`SIMD fixtures: ${rows} rows, ${calls} solver pairs with equal bits`);
});
