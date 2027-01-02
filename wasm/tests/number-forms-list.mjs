// The number forms of the JavaScript package: docs/wasm-number-forms.tsv agrees with docs/number-forms.tsv,
// with wasm/js/roots.d.ts and with the page wasm/js/README.md. Needs no WebAssembly module.
// Run: node --test wasm/tests/number-forms-list.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const table = (name) => {
  const lines = readFileSync(join(repo, name), 'utf8').split('\n').filter(l => l && !l.startsWith('#'));
  const head = lines[0].split('\t');
  return lines.slice(1).map(l => Object.fromEntries(l.split('\t').map((v, i) => [head[i], v])));
};
const list = table('docs/number-forms.tsv');
const mine = table('docs/wasm-number-forms.tsv');
const types = readFileSync(join(repo, 'wasm/js/roots.d.ts'), 'utf8');
const page = readFileSync(join(repo, 'wasm/js/README.md'), 'utf8');
const section = page.split('\n## ').find(s => s.startsWith('Number types')) ?? '';

test('each row of the list has a row here', () => {
  assert.deepEqual(mine.map(r => r.function), list.map(r => r.function));
});

test('a form of the list is here, or the reason is written', () => {
  for (const row of list) {
    const here = mine.find(r => r.function === row.function);
    for (const form of ['ratio', 'integer']) {
      assert.equal(row[form] === '-' || row[form] === '', true, `${row.function}: the list has ${form}; this package has no such form`);
      assert.equal(here[form], '-');
    }
    if (row.f32 !== '-') {
      if (here.f32 === '-') {
        // Named on the page with its reason.
        assert.ok(section.includes(`\`${here.js_name === '-' ? row.function : here.js_name}\``), `${row.function}: ${row.function} is not named in Number types`);
        assert.ok(here.reason.length > 0);
      } else {
        const method = here.f32.replace(/^f32\./, '');
        assert.ok(new RegExp(`^  ${method}\\(`, 'm').test(types), `${method} is not in roots.d.ts`);
      }
    } else {
      assert.equal(here.f32, '-');
    }
  }
});
