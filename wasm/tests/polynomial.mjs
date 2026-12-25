// Polynomial roots in the WebAssembly wrapper. The reference roots are read in place from
// tests/fixtures_polynomial/polynomial_roots.tsv, with the tolerance of tests/polynomial.rs.
// Run: RICEMATH_ROOTS_WASM=<path> node --test wasm/tests/polynomial.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, RootsError, STATUS } from '../js/roots.js';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '..', '..');
const wasm = process.env.RICEMATH_ROOTS_WASM ?? join(repo, 'target', 'wasm', 'ricemath_roots_wasm.wasm');
const roots = await load(readFileSync(wasm));
const EPS = 2 ** -52;

const rows = readFileSync(join(repo, 'tests', 'fixtures_polynomial', 'polynomial_roots.tsv'), 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#')).slice(1).map(l => {
    const f = l.split('\t');
    return { id: f[0], c: f[3].split(',').map(Number),
      want: f[4].split(';').map(p => p.split(':').map(Number)),
      kappa: f[5].split(';').map(Number), mult: f[6].split(';').map(Number) };
  });
const tolerance = (row, k) => {
  const n = row.c.length - 1;
  return 16 * (4 * n * EPS * row.kappa[k]) ** (1 / row.mult[k])
    + 4 * EPS * Math.hypot(...row.want[k]);
};
// Match each reference root to the nearest unused computed root.
const distances = (row, re, im) => {
  const used = new Set();
  return row.want.map(([wr, wi]) => {
    let best = -1;
    let bd = Infinity;
    re.forEach((r, j) => {
      const d = Math.hypot(r - wr, im[j] - wi);
      if (!used.has(j) && d < bd) { best = j; bd = d; }
    });
    used.add(best);
    return bd;
  });
};

test('polynomialRoots matches the reference rows', () => {
  for (const row of rows) {
    const { re, im } = roots.polynomialRoots(row.c);
    distances(row, re, im).forEach((d, k) => {
      assert.ok(d <= tolerance(row, k), `${row.id} root ${k}: ${d} > ${tolerance(row, k)}`);
    });
    // Complex roots are exact conjugate pairs.
    re.forEach((r, j) => {
      if (im[j] > 0) assert.ok(re.some((s, i) => s === r && im[i] === -im[j]), row.id);
    });
  }
});

test('quadraticRoots and cubicRoots match the reference rows', () => {
  for (const row of rows.filter(r => ['random.02', 'random.03'].includes(r.id))) {
    const c = [...row.c].reverse();
    const { re, im } = row.c.length === 3 ? roots.quadraticRoots(...c) : roots.cubicRoots(...c);
    distances(row, re, im).forEach((d, k) => assert.ok(d <= tolerance(row, k), `${row.id} ${k}`));
  }
  assert.deepEqual(roots.quadraticRoots(1, -3, 2), { re: [1, 2], im: [0, 0] });
});

test('polynomialRootErrors bounds the distance', () => {
  const { re, im } = { re: [1, 2 + 1e-9], im: [0, 0] };
  const errors = roots.polynomialRootErrors([2, -3, 1], re, im);
  assert.equal(errors[0], 0);
  assert.ok(errors[1] > 1e-9 && errors[1] < 3e-9);
});

test('polynomialRootsWorkLen is 3 (degree + 1)', () => {
  assert.equal(roots.polynomialRootsWorkLen(4), 15);
});

test('invalid input gives a RootsError, and the module still works', () => {
  for (const call of [
    () => roots.quadraticRoots(0, 1, 1),
    () => roots.cubicRoots(0, 1, 1, 1),
    () => roots.polynomialRoots([1]),
    () => roots.polynomialRoots([1, 0, 0]),
    () => roots.polynomialRoots([1, NaN, 1]),
    () => roots.polynomialRoots(new Array(200).fill(1)),
    () => roots.polynomialRootErrors([1, 1, 1], [0], [0]),
  ]) {
    assert.throws(call, e => e instanceof RootsError && e.status === STATUS.INVALID_INPUT);
  }
  assert.deepEqual(roots.quadraticRoots(1, -3, 2).re, [1, 2]);
});

test('the iteration limit reports partial roots', () => {
  const wilkinson = rows.find(r => r.id === 'wilkinson.20');
  assert.throws(() => roots.polynomialRoots(wilkinson.c, { maxIter: 1 }),
    e => e instanceof RootsError && e.status === STATUS.ITERATION_LIMIT
      && e.partial.re.length === 20);
});
