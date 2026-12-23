// Timing is observational: no speed threshold is asserted by the gate.
import assert from 'node:assert/strict';
import { readFileSync, statSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { load } from './js/roots.js';

const normalPath = 'target/wasm/pilot-normal-default.wasm';
const simdPath = 'target/wasm/pilot-simd128-default.wasm';
const normal = readFileSync(normalPath);
const simdSource = readFileSync(simdPath);
const scalar = await load(normal, { simdSource, simd: 'off' });
const simd = await load(normal, { simdSource, simd: 'on' });
const callback = x => x * x * x - parameter;
let parameter = 1;
let checksum = 0;
const samples = 5;
const median = a => a.sort((x, y) => x - y)[Math.floor(a.length / 2)];
console.log(`Node ${process.version}; ${process.platform}/${process.arch}; ${samples} alternating samples, median ns/value.`);
console.log(`Normal module: ${statSync(normalPath).size} bytes; SIMD128 module: ${statSync(simdPath).size} bytes.`);
console.log('| solver | type | values | normal ns/value | SIMD128 ns/value | speed-up |');
console.log('|---|---|---:|---:|---:|---:|');
for (const method of ['bisect', 'chandrupatla']) {
  for (const type of ['f64', 'f32']) {
    const a = scalar[type][method], b = simd[type][method];
    for (let i = 0; i < 3000; i++) { parameter = 1 + 7 * i / 3000; a(callback, 0, 3); b(callback, 0, 3); }
    for (const count of [1, 1000, 100000]) {
      const inputs = Float64Array.from({ length: count }, (_, k) => 1 + 7 * k / count);
      // All fields, including signed zero, must match before timing.
      for (const p of inputs) { parameter = p; assert.deepEqual(a(callback, 0, 3), b(callback, 0, 3)); }
      const timings = [[], []];
      const repetitions = count === 1 ? 1000 : 1;
      for (let sample = 0; sample < samples; sample++) {
        for (const which of sample % 2 ? [1, 0] : [0, 1]) {
          const solve = which === 0 ? a : b;
          const start = performance.now();
          for (let repeat = 0; repeat < repetitions; repeat++) {
            for (const p of inputs) { parameter = p; checksum += solve(callback, 0, 3).root; }
          }
          timings[which].push((performance.now() - start) * 1e6 / (count * repetitions));
        }
      }
      const t0 = median(timings[0]), t1 = median(timings[1]);
      console.log(`| \`${method}\` | ${type} | ${count} | ${t0.toFixed(3)} | ${t1.toFixed(3)} | ${(t0 / t1).toFixed(3)}x |`);
    }
  }
}
assert.ok(Number.isFinite(checksum));
