// README test: runs the first "## Example (Node)" block of wasm/js/README.md and checks sections and links.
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

const SECTIONS = ['# @ricemath/roots', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

test('sections are in the order of the row', () => {
  const found = [];
  let fence = false;
  for (const l of lines) {
    if (l.startsWith('```')) fence = !fence;
    if (!fence && l.startsWith('#')) found.push(l);
  }
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names ricemath-roots-rust', () => {
  lines.forEach((l, i) => {
    assert.ok(!l.includes('ricemath-roots-rust'), `line ${i + 1} names ricemath-roots-rust: ${l}`);
  });
  for (const m of readme.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(m[1].startsWith('https://'), `link ${m[1]} must start with https://`);
  }
  for (const m of readme.matchAll(/\b(?:https?|ftp):\/\/\S+/g)) {
    assert.ok(m[0].startsWith('https://'), `URL ${m[0]} must start with https://`);
  }
});

test('first Node example runs on the built package and prints the expected output', () => {
  const start = lines.indexOf('## Example (Node)');
  assert.ok(start >= 0, 'section exists');
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(open > start && close > open, 'code block exists');
  const code = lines.slice(open + 1, close);
  const expected = code.filter(l => /^\s*\/\/ => /.test(l)).map(l => l.replace(/^\s*\/\/ => /, ''));
  assert.ok(expected.length > 0, 'expected output in comments');

  const dir = mkdtempSync(join(tmpdir(), 'ricemath-roots-readme-'));
  try {
    const wasm = [join(jsDir, 'roots.wasm'), join(repo, 'target/wasm/ricemath_roots_wasm.wasm')].find(existsSync);
    assert.ok(wasm, 'built module exists');
    copyFileSync(join(jsDir, 'roots.js'), join(dir, 'roots.js'));
    copyFileSync(wasm, join(dir, 'roots.wasm'));
    const script = join(dir, 'example.mjs');
    writeFileSync(script, code.join('\n').replace('@ricemath/roots', './roots.js') + '\n');
    const out = execFileSync('node', [script], { encoding: 'utf8' }).trimEnd().split('\n');
    assert.deepEqual(out, expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
