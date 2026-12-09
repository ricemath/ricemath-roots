import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, RootsError, STATUS } from '../../wasm/js/roots.js';

async function main() {
  assert.equal(process.argv.length, 3,
    'usage: node tools/wasm-replay/smoke.mjs <path of the .wasm file>');
  let checks = 0;
  const check = (name, run) => {
    try {
      run();
    } catch (error) {
      error.message = `${name}: ${error.message}`;
      throw error;
    }
    checks++;
  };
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  check('module imports', () => assert.deepEqual(WebAssembly.Module.imports(module), [
    { module: 'env', name: 'rm_roots_host', kind: 'function' },
  ]));
  const roots = await load(module);
  const quadratic = x => x * x - 2;
  const methods = ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders',
    'newton', 'halley'];
  const status = (code, extra = () => true) => error =>
    error instanceof RootsError && error.status === code && extra(error);

  for (const [precision, tolerance] of [['f64', 1e-10], ['f32', 1e-5]]) {
    const solvers = roots[precision];
    for (const method of methods) {
      check(`${precision}.${method}`, () => {
        let calls = 0;
        const f = x => {
          calls++;
          if (method === 'newton') return [quadratic(x), 2 * x];
          if (method === 'halley') return [quadratic(x), 2 * x, 2];
          return quadratic(x);
        };
        const result = solvers[method](f, 0, 2, ...(
          ['newton', 'halley'].includes(method) ? [1] : []));
        assert.ok(Math.abs(result.root - Math.SQRT2) <= tolerance,
          `root ${result.root} must approximate sqrt(2)`);
        assert.ok(['tolerance', 'exact_zero', 'no_progress'].includes(result.stop));
        assert.ok(result.lo <= result.root && result.root <= result.hi);
        assert.equal(result.evaluations, calls, 'evaluation count');
      });
    }
    check(`${precision}.expandBracket`, () => {
      const { fLo, fHi } = solvers.expandBracket(quadratic, 1, 1.1, 2, 10);
      assert.ok(fLo === 0 || fHi === 0 || (fLo < 0 && fHi > 0) || (fHi < 0 && fLo > 0));
    });
    check(`${precision} no sign change`, () => {
      assert.throws(() => solvers.bisect(x => x * x + 1, -1, 1),
        status(1, error => error.code === 'no_sign_change'));
    });
    check(`${precision} zero iterations`, () => {
      assert.throws(() => solvers.bisect(quadratic, 0, 2, { maxIter: 0 }), status(3));
    });
    check(`${precision} iteration limit`, () => {
      assert.throws(() => solvers.bisect(quadratic, 0, 2, { maxIter: 1 }),
        status(4, error => error.partial.iterations === 1 && Number.isNaN(error.partial.value)));
    });
    for (const maxIter of [-1, 1.5]) {
      check(`${precision} invalid maxIter ${maxIter}`, () => {
        let calls = 0;
        assert.throws(() => solvers.bisect(x => { calls++; return quadratic(x); },
          0, 2, { maxIter }), status(3));
        assert.equal(calls, 0, 'invalid count must not call the callback');
      });
    }
    check(`${precision} repeated callback exceptions`, () => {
      const before = solvers.brent(quadratic, 0, 2).root;
      const boom = new Error('boom');
      for (let i = 0; i < 20000; i++) {
        assert.throws(() => solvers.brent(() => { throw boom; }, 0, 2),
          error => error === boom);
      }
      const after = solvers.brent(quadratic, 0, 2).root;
      const bytes = value => {
        const buffer = new ArrayBuffer(8);
        new DataView(buffer).setFloat64(0, value);
        return new Uint8Array(buffer);
      };
      assert.deepEqual(bytes(after), bytes(before), 'root bits after exceptions');
    });
    check(`${precision} nested calls`, () => {
      let calls = 0;
      const outer = solvers.brent(x => {
        const inner = roots.f64.brent(y => y - 0.5, 0, 1);
        assert.equal(inner.root, 0.5, 'inner root');
        calls++;
        return quadratic(x);
      }, 0, 2);
      assert.ok(calls > 0);
      assert.ok(Math.abs(outer.root - Math.SQRT2) <= tolerance, 'outer root');
      assert.equal(outer.evaluations, calls);
    });
  }
  for (const suffix of ['', '_f32']) {
    for (const method of [8, 100, 0xffffffff]) {
      check(`raw solve${suffix} bad method ${method}`, () => {
        const solve = roots.exports[`rm_roots_wasm_solve${suffix}`];
        const resultPtr = roots.exports[`rm_roots_wasm_result_ptr${suffix}`]() >>> 0;
        const before = new Uint8Array(roots.exports.memory.buffer, resultPtr, 32).slice();
        const result = solve(method, 0, 0, 2, 1, 1e-6, 1e-6, 100);
        assert.equal(result, STATUS.UNKNOWN_METHOD, 'status of a bad method index');
        assert.equal(result, 100, 'UNKNOWN_METHOD is status 100');
        const after = new Uint8Array(roots.exports.memory.buffer, resultPtr, 32);
        assert.deepEqual(after.slice(), before, 'result buffer must not change');
        const name = roots.exports.rm_roots_wasm_status_name(result) >>> 0;
        const bytes = new Uint8Array(roots.exports.memory.buffer, name);
        const text = new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
        assert.equal(text, 'unknown_method', 'status name');
      });
    }
  }
  const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  check('version', () => {
    const version = cargo.match(/^version\s*=\s*"([^"]+)"/m);
    assert.ok(version, 'Cargo.toml version line');
    assert.equal(roots.version, version[1]);
  });
  console.log(`wasm smoke: ${checks} checks passed`);
}

try {
  await main();
} catch (error) {
  console.error(`wasm smoke: ${error.message}`);
  process.exitCode = 1;
}
