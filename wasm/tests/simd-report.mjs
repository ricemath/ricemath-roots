// Given the recorded pilot, ensure both candidates and the packaging decision are documented.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

test('the WASM benchmark report has both builds at every size and the single-build decision', () => {
  const report = readFileSync('docs/benchmarks.md', 'utf8').split('## WebAssembly SIMD128 pilot')[1];
  assert.ok(report);
  const rows = report.split('\n').filter(line => /^\| `(bisect|chandrupatla)` \|/.test(line));
  assert.equal(rows.length, 12);
  for (const method of ['bisect', 'chandrupatla']) {
    for (const type of ['f64', 'f32']) {
      for (const count of [1, 1000, 100000]) {
        const row = rows.find(line => line.startsWith(`| \`${method}\` | ${type} | ${count} |`));
        assert.ok(row);
        const values = row.split('|').slice(4, 7).map(x => Number(x.trim().replace(/x$/, '')));
        assert.ok(values.every(x => Number.isFinite(x) && x > 0));
        assert.ok(Math.abs(values[0] / values[1] - values[2]) < 0.0006);
        assert.ok(values[2] < 1.2, 'the recorded numbers support the single-build decision');
      }
    }
  }
  assert.match(report, /Decision: keep one normal build in the npm package/);
  assert.match(report, /Do not extend the second-build\npilot to the other libraries/);
  const pkg = JSON.parse(readFileSync('wasm/js/package.json', 'utf8'));
  assert.deepEqual(pkg.files.filter(x => x.endsWith('.wasm')), ['roots.wasm']);
  const example = "const roots = await load(undefined, { simd: 'off' });\nconsole.log(roots.f64.bisect(x => x, -1, 1).root);\n// => 0";
  for (const path of ['wasm/js/README.md', 'docs/pages/functions.md']) {
    assert.ok(readFileSync(path, 'utf8').includes(example), `${path} has the checked README example`);
  }
});
