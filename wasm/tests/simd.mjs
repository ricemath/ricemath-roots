// Given two builds, exercise selection independently of the host's SIMD support.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import { load } from '../js/roots.js';

const normal = readFileSync('target/wasm/ricemath_roots_wasm.wasm');
const invalid = new Uint8Array([0]);

test('without SIMD128 the loader uses the normal build', async () => {
  const validate = WebAssembly.validate;
  let probes = 0;
  WebAssembly.validate = bytes => {
    probes++;
    assert.equal(validate(bytes), true, 'the feature probe is a valid SIMD module');
    return false;
  };
  try {
    const roots = await load(normal, { simdSource: invalid });
    assert.equal(roots.f64.bisect(x => x, -1, 1).root, 0);
    assert.equal(probes, 1);
    await assert.rejects(load(normal, { simdSource: invalid, simd: 'on' }), /SIMD128/);
    assert.equal((await load(normal, { simdSource: invalid, simd: 'off' })).version, roots.version);
  } finally {
    WebAssembly.validate = validate;
  }
});

test('SIMD128 support selects the supplied second build and off forces normal', async () => {
  await assert.rejects(load(normal, { simdSource: invalid }), WebAssembly.CompileError);
  const roots = await load(normal, { simdSource: invalid, simd: 'off' });
  assert.equal(roots.f32.bisect(x => x, -1, 1).root, 0);
  await assert.rejects(load(normal, { simd: 'on' }), /simdSource/);
  await assert.rejects(load(normal, { simd: 'invalid' }), /simd/);
});
