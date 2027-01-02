// The f32 form of each scalar solver in docs/wasm-number-forms.tsv, with the example of the list:
// its result is a single-precision number and is close to the f64 result. Also a bracket above the range of f32.
// Run: RICEMATH_ROOTS_WASM=<path> node --test wasm/tests/number-forms.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, RootsError } from '../js/roots.js';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const wasm = process.env.RICEMATH_ROOTS_WASM ?? join(repo, 'target', 'wasm', 'ricemath_roots_wasm.wasm');
const roots = await load(readFileSync(wasm));
const rows = readFileSync(join(repo, 'docs', 'wasm-number-forms.tsv'), 'utf8').split('\n')
  .filter(l => l && !l.startsWith('#')).slice(1).map(l => l.split('\t'))
  .filter(c => c[2].startsWith('f32.')).map(c => ({ plain: c[0], name: c[1] }));

const f = x => x * x - 2;
const fd1 = x => [x * x - 2, 2 * x];
const fd2 = x => [x * x - 2, 2 * x, 2];
const call = (s, name) => {
  if (name === 'newton') return s.newton(fd1, 0, 2, 1);
  if (name === 'halley') return s.halley(fd2, 0, 2, 1);
  if (name === 'expandBracket') return s.expandBracket(x => x - 2, 0, 1, 2, 4);
  return s[name](f, 0, 2);
};

test('the list names nine f32 solvers', () => {
  assert.equal(rows.length, 9);
});

test('each f32 solver gives a single-precision result near the f64 result', () => {
  for (const { plain, name } of rows) {
    const a = call(roots.f64, name);
    const b = call(roots.f32, name);
    if (name === 'expandBracket') {
      assert.equal(Math.fround(b.lo), b.lo, plain);
      assert.equal(Math.fround(b.hi), b.hi, plain);
      assert.equal(b.lo, a.lo, plain);
      assert.equal(b.hi, a.hi, plain);
    } else {
      assert.equal(Math.fround(b.root), b.root, `${plain}: root is not single precision`);
      assert.ok(Math.abs(b.root - a.root) < 1e-5, `${plain}: ${b.root} against ${a.root}`);
    }
  }
});

test('a bracket above the range of f32 is an error, not a result', () => {
  for (const { name } of rows.filter(r => r.name === 'bisect' || r.name === 'brent')) {
    assert.throws(() => roots.f32[name](f, 0, 1e39), RootsError, name);
  }
});
