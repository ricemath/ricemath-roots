// Systems of equations in the WebAssembly wrapper. The reference roots are read in place from
// tests/systems_data/systems.tsv. Run: RICEMATH_ROOTS_WASM=<path> node --test wasm/tests/system.mjs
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

const rows = new Map(readFileSync(join(repo, 'tests', 'systems_data', 'systems.tsv'), 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#')).map(l => l.split('\t')).map(c => [c[0], c]));
const nums = s => (s ?? '').split(';').filter(t => t && t !== 'none').map(Number);
const data = name => { const c = rows.get(name); return { x0: nums(c[2]), data: nums(c[3]), root: nums(c[4]) }; };
const err = (a, b) => Math.max(...a.map((v, i) => Math.abs(v - b[i])));

const circle = x => [x[0] * x[0] + x[1] * x[1] - 4, x[0] * x[1] - 1];
const circleJ = x => [2 * x[0], 2 * x[1], x[1], x[0]];
const rosenbrock = x => [10 * (x[1] - x[0] * x[0]), 1 - x[0]];
const rosenbrockJ = x => [-20 * x[0], 10, -1, 0];
const N = 10;
const h = 1 / (N + 1);
const boundary = x => x.map((xi, i) => {
  const t = (i + 1) * h; const w = xi + t + 1;
  return 2 * xi - (i > 0 ? x[i - 1] : 0) - (i + 1 < N ? x[i + 1] : 0) + h * h * w * w * w / 2;
});
const boundaryJ = x => {
  const j = new Array(N * N).fill(0);
  x.forEach((xi, i) => {
    const w = xi + (i + 1) * h + 1;
    j[i * N + i] = 2 + 1.5 * h * h * w * w;
    if (i > 0) j[i * N + i - 1] = -1;
    if (i + 1 < N) j[i * N + i + 1] = -1;
  });
  return j;
};

// Given the reference problems, When solved with both Jacobians, Then the roots agree with the oracle to 1e-9.
test('replays the reference roots', () => {
  for (const [name, f, j] of [['rosenbrock', rosenbrock, rosenbrockJ],
    ['circle_hyperbola', circle, circleJ], ['boundary10', boundary, boundaryJ]]) {
    const c = data(name);
    const a = roots.solveSystem(f, c.x0);
    const b = roots.solveSystemWithJacobian(f, j, c.x0);
    assert.equal(a.stop, 'residual', name);
    assert.equal(b.stop, 'residual', name);
    assert.ok(err(a.x, c.root) < 1e-9 && err(b.x, c.root) < 1e-9, name);
    assert.equal(a.jacobianEvaluations, 0);
    assert.ok(b.jacobianEvaluations > 0);
  }
});

// Given a linear system with 4 unknowns and its exact Jacobian, Then one Newton step reaches the root.
test('linear system in one step', () => {
  const c = data('linear4');
  const f = x => [0, 1, 2, 3].map(i => [0, 1, 2, 3].reduce((s, j) => s + c.data[i * 4 + j] * x[j], 0) - c.data[16 + i]);
  const r = roots.solveSystemWithJacobian(f, () => c.data.slice(0, 16), c.x0);
  assert.equal(r.iterations, 1);
  assert.ok(err(r.x, c.root) < 1e-13);
  assert.ok(r.condition > 1 && r.condition < 10);
});

// Given a system without a root, Then the stop is no_progress; and a limit of 11 calls gives evaluation_limit.
test('stop reasons', () => {
  assert.equal(roots.solveSystem(x => [x[0] * x[0] + 1], [1]).stop, 'no_progress');
  const c = data('boundary10');
  const r = roots.solveSystem(boundary, c.x0, { maxEvals: 11 });
  assert.equal(r.stop, 'evaluation_limit');
  assert.ok(r.evaluations <= 11);
});

// Given a callback that refuses x > 5, Then the solver recovers and finds sqrt(2).
test('refused points', () => {
  const r = roots.solveSystem(x => (x[0] > 5 ? null : [x[0] * x[0] - 2]), [0.1]);
  assert.equal(r.stop, 'residual');
  assert.ok(Math.abs(r.x[0] - Math.SQRT2) < 1e-9);
});

// Given a callback that throws, Then the error comes out of solveSystem and the module stays usable.
test('an exception in a callback does not cross the C call', () => {
  const boom = new Error('boom');
  assert.throws(() => roots.solveSystem(() => { throw boom; }, [1]), e => e === boom);
  assert.throws(() => roots.solveSystem(() => [1, 2, 3], [1]), RangeError);
  assert.equal(roots.solveSystem(circle, [2, 0.5]).stop, 'residual');
});

// Given invalid input, Then the status is invalid_input.
test('invalid input', () => {
  const bad = (...args) => assert.throws(() => roots.solveSystem(...args),
    e => e instanceof RootsError && e.status === STATUS.INVALID_INPUT);
  bad(circle, []);
  bad(circle, new Array(51).fill(1));
  bad(circle, [NaN, 1]);
  bad(circle, [2, 0.5], { fTol: -1 });
  bad(circle, [2, 0.5], { scale: [1] });
  bad(circle, [2, 0.5], { step: [1, -1] });
  bad(() => null, [1]);
  assert.equal(roots.systemWorkLen(2), 30);
  assert.equal(roots.systemWorkLen(51), 0);
  assert.equal(roots.systemDefaults().maxEvals, 10000);
});
