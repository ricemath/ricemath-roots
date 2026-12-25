// README test: runs every example block of wasm/js/README.md and checks sections and links.
// Run: node --test wasm/tests/readme.mjs   (needs target/wasm/ricemath_roots_wasm.wasm or wasm/js/roots.wasm)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const jsDir = join(here, '..', 'js');
const repo = join(here, '..', '..');
const readme = readFileSync(join(jsDir, 'README.md'), 'utf8');
const lines = readme.split('\n');

const SECTIONS = ['# @ricemath/roots, for JavaScript and TypeScript', '## Install', '## Quick start', '## TypeScript', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

test('sections are in the order of the row', () => {
  const found = [];
  let fence = false;
  for (const l of lines) {
    if (l.startsWith('```')) fence = !fence;
    if (!fence && /^#{1,2} /.test(l)) found.push(l);
  }
  assert.deepEqual(found, SECTIONS);
  const fns = ['defaults', 'bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley', 'expandBracket', 'solveSystem', 'solveSystemWithJacobian'];
  const heads = lines.filter(l => l.startsWith('### `')).map(l => l.slice(5, -1));
  assert.deepEqual(heads, fns);
  for (const f of fns.slice(1)) {
    const body = readme.split('### `' + f + '`')[1].split('\n### ')[0];
    for (const key of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(body.includes('**' + key + ':**'), f + ' lacks ' + key);
    }
  }
});

test('every link starts with https:// and no line names ricemath-roots-rust', () => {
  lines.forEach((l, i) => {
    assert.ok(!l.includes('ricemath-roots-rust'), `line ${i + 1} names ricemath-roots-rust: ${l}`);
  });
  for (const m of readme.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `link ${m[1]} must start with https:// or #`);
  }
  for (const m of readme.matchAll(/\b(?:https?|ftp):\/\/\S+/g)) {
    assert.ok(m[0].startsWith('https://'), `URL ${m[0]} must start with https://`);
  }
});

// Given each js block with `// => ` lines in Quick start, Functions, when it runs on the built package, then it prints those lines.
function jsBlocks(from, to) {
  const out = [];
  const start = lines.indexOf(from);
  const end = lines.indexOf(to);
  assert.ok(start >= 0 && end > start, 'sections exist');
  for (let i = start; i < end; i++) {
    if (lines[i] !== '```js') continue;
    const close = lines.findIndex((l, j) => j > i && l === '```');
    out.push(lines.slice(i + 1, close));
    i = close;
  }
  return out;
}

test('each example on the page runs on the built package and prints the shown output', () => {
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-roots-readme-'));
  try {
    const wasm = [join(jsDir, 'roots.wasm'), join(repo, 'target/wasm/ricemath_roots_wasm.wasm')].find(existsSync);
    assert.ok(wasm, 'built module exists');
    copyFileSync(join(jsDir, 'roots.js'), join(dir, 'roots.js'));
    copyFileSync(wasm, join(dir, 'roots.wasm'));
    const blocks = jsBlocks('## Quick start', '## Errors').filter(code => code.some(l => /^\s*\/\/ => /.test(l)));
    assert.ok(blocks.length >= 14, 'two quick start blocks and thirteen function blocks');
    for (const code of blocks) {
      const expected = code.filter(l => /^\s*\/\/ => /.test(l)).map(l => l.replace(/^\s*\/\/ => /, ''));
      const head = code.some(l => l.startsWith('import ')) ? [] :
        ["import { load, RootsError } from './roots.js';", 'const roots = await load();'];
      const script = join(dir, 'example.mjs');
      writeFileSync(script, [...head, ...code].join('\n').replace('@ricemath/roots', './roots.js') + '\n');
      const out = execFileSync('node', [script], { encoding: 'utf8' }).trimEnd().split('\n');
      assert.deepEqual(out, expected, code.join('\n'));
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
