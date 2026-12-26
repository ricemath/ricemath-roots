// Real root count and isolation in the WebAssembly wrapper. The reference rows are read in place from
// tests/fixtures_sturm/sturm.tsv, with the rules of tests/sturm.rs.
// Run: RICEMATH_ROOTS_WASM=<path> node --test wasm/tests/sturm.mjs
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

const rows = readFileSync(join(repo, 'tests', 'fixtures_sturm', 'sturm.tsv'), 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#')).slice(1).map(l => {
    const f = l.split('\t');
    return { id: f[0], c: f[2].split(',').map(Number), count: Number(f[3]),
      roots: f[4].split(';').filter(Boolean).map(Number),
      ivs: f[5].split(';').map(s => {
        const [ends, n] = s.split(':');
        const [a, b] = ends.split(',');
        const [an, ad] = a.split('/').map(Number);
        const [bn, bd] = b.split('/').map(Number);
        return { iv: [an, ad, bn, bd], n: Number(n) };
      }), well: f[6] === '1' };
  });

const overflow = (e) => e instanceof RootsError && e.status === STATUS.OVERFLOW;
const orOverflow = (fn) => { try { return fn(); } catch (e) { if (overflow(e)) return null; throw e; } };

test('hand cases', () => {
  assert.equal(roots.countRealRoots([-2, 0, 1]), 2);
  assert.equal(roots.countRealRoots([-2n, 0n, 1n]), 2);
  assert.equal(roots.countRealRootsIn([-2, 0, 1], 0, 1, 2, 1), 1);
  assert.equal(roots.countRealRoots([1, -3, 0, 1]), 3);
  assert.equal(roots.countPositiveRoots([1, -3, 0, 1]), 2);
  assert.equal(roots.countNegativeRoots([1, -3, 0, 1]), 1);
  assert.equal(roots.countRealRootsRational([-1, 0, 1], [4, 1, 1]), 2);
  assert.equal(roots.countRealRootsInRational([-1, 0, 1], [4, 1, 1], 0, 1, 1, 1), 1);
  assert.equal(roots.hasMultipleRoot([2, -3, 0, 1]), true);
  assert.equal(roots.hasMultipleRoot([1, -3, 0, 1]), false);
  assert.equal(roots.signChanges([1, -3, 0, 1]), 2);
  assert.equal(roots.rootBound([1, -3, 0, 1]), 4);
  assert.deepEqual(roots.realRoots([-3, 10, -9, 2]).map(r => r.root), [0.5, 1, 3]);
});

test('fixture counts are exact or Overflow', () => {
  let exact = 0;
  for (const r of rows) {
    const n = orOverflow(() => roots.countRealRoots(r.c));
    if (n !== null) { assert.equal(n, r.count, r.id); exact += 1; }
    for (const { iv, n: want } of r.ivs) {
      const got = orOverflow(() => roots.countRealRootsIn(r.c, ...iv));
      if (got !== null) assert.equal(got, want, `${r.id} ${iv}`);
    }
  }
  assert.ok(exact >= 80, `only ${exact} exact counts`);
});

test('fixture isolation and refinement', () => {
  let done = 0;
  for (const r of rows) {
    const iv = orOverflow(() => roots.isolateRealRoots(r.c));
    if (iv === null) continue;
    done += 1;
    assert.equal(iv.length, r.count, r.id);
    iv.forEach(({ lo, hi }, k) => {
      const inside = r.roots.filter(x => (lo < x && x <= hi) || (lo === hi && x === lo));
      assert.equal(inside.length, 1, `${r.id} interval ${k}`);
      if (k > 0) assert.ok(iv[k - 1].hi <= lo, `${r.id} order`);
    });
    const out = roots.realRoots(r.c);
    assert.equal(out.length, iv.length);
    r.roots.forEach((x, k) => {
      const sep = Math.min(Number.MAX_VALUE, ...r.roots.filter(y => y !== x).map(y => Math.abs(y - x)));
      if (!r.well || sep < 1) return;
      const ulp = Math.max(EPS * Math.max(Math.abs(x), Number.MIN_VALUE), 1e-300);
      assert.ok(Math.abs(out[k].root - x) <= 4 * ulp, `${r.id} root ${k}`);
    });
  }
  assert.ok(done >= 50, `only ${done} rows isolated`);
});

test('refine tolerance', () => {
  const iv = roots.isolateRealRoots([-2, 0, 1]);
  const out = roots.refineRealRoots([-2, 0, 1], iv, 1e-3);
  assert.ok(Math.abs(out[1].root - Math.SQRT2) <= 1e-3);
  assert.ok(out[1].width <= 1e-3 + 4 * EPS);
});

test('invalid input is refused', () => {
  const bad = (fn) => assert.throws(fn, (e) => e instanceof RootsError && e.status === STATUS.INVALID_INPUT);
  bad(() => roots.countRealRoots([]));
  bad(() => roots.countRealRoots([0, 0, 0]));
  bad(() => roots.countRealRoots(new Array(32).fill(1)));
  bad(() => roots.countRealRoots([1.5, 1]));
  bad(() => roots.countRealRoots([2 ** 60, 1]));
  bad(() => roots.countRealRoots([1n << 70n, 1n]));
  bad(() => roots.countRealRoots(['1', 1]));
  bad(() => roots.countRealRootsIn([-2, 0, 1], 2, 1, 1, 1));
  bad(() => roots.countRealRootsIn([-2, 0, 1], 0, 0, 1, 1));
  bad(() => roots.countRealRootsRational([1, 1], [1]));
  bad(() => roots.refineRealRoots([-2, 0, 1], [{ lo: 0, hi: 2 }], -1));
  bad(() => roots.refineRealRoots([-2, 0, 1], [{ lo: 2, hi: 3 }], 0));
});

test('overflow is an error', () => {
  const p = new Array(31).fill(0);
  p[30] = 1;
  p[0] = -1;
  assert.throws(() => roots.countRealRootsIn(p, 0, 1, 2n ** 62n, 1),
    (e) => e instanceof RootsError && e.status === STATUS.OVERFLOW);
});
