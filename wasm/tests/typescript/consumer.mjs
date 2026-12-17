// Gate step: stage the package as a user gets it (files of package.json next to the built roots.wasm),
// compile the TypeScript application and the README example with tsc, and run them with node.
// Run: RICEMATH_ROOTS_WASM=target/wasm/ricemath_roots_wasm.wasm node --test wasm/tests/typescript/consumer.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const jsDir = join(here, '..', '..', 'js');
const repo = join(here, '..', '..', '..');
const wasm = resolve(process.env.RICEMATH_ROOTS_WASM ?? join(repo, 'target/wasm/ricemath_roots_wasm.wasm'));

function readmeExample() {
  const lines = readFileSync(join(jsDir, 'README.md'), 'utf8').split('\n');
  const start = lines.indexOf('## TypeScript');
  assert.ok(start >= 0, 'README has a TypeScript section');
  const open = lines.findIndex((l, i) => i > start && l === '```ts');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(open > start && close > open, 'TypeScript section has a ts block');
  return lines.slice(open + 1, close).join('\n') + '\n';
}

// Copies the package files into a temporary consumer project and returns its folder.
function stage(mutateTypes) {
  assert.ok(existsSync(wasm), `built module ${wasm} exists`);
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-roots-ts-'));
  const pkg = join(dir, 'node_modules', '@ricemath', 'roots');
  mkdirSync(pkg, { recursive: true });
  for (const f of ['package.json', 'roots.js', 'roots.d.ts']) copyFileSync(join(jsDir, f), join(pkg, f));
  copyFileSync(wasm, join(pkg, 'roots.wasm'));
  if (mutateTypes) {
    const p = join(pkg, 'roots.d.ts');
    writeFileSync(p, mutateTypes(readFileSync(p, 'utf8')));
  }
  writeFileSync(join(dir, 'package.json'), JSON.stringify({ type: 'module', private: true }) + '\n');
  for (const f of ['tsconfig.json', 'app.ts']) copyFileSync(join(here, f), join(dir, f));
  writeFileSync(join(dir, 'readme-example.ts'), readmeExample());
  return dir;
}

function tsc(dir) {
  return spawnSync('tsc', ['-p', join(dir, 'tsconfig.json')], { cwd: dir, encoding: 'utf8' });
}
function run(dir, file) {
  return spawnSync('node', [join(dir, 'out', file)], { cwd: dir, encoding: 'utf8' });
}

// Given the built package, when the application is compiled with strict settings and run on roots.wasm,
// then tsc reports no error, every solver returns the expected root and a bracket with no sign change throws.
test('the application compiles under strict settings and every solver returns the expected root', () => {
  const dir = stage();
  try {
    const c = tsc(dir);
    assert.equal(c.status, 0, c.stdout + c.stderr);
    const r = run(dir, 'app.js');
    assert.equal(r.status, 0, r.stderr);
    const names = ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley'];
    const expected = [];
    for (const p of ['f64', 'f32']) {
      for (const n of names) expected.push(`${p}.${n}: ok`);
      expected.push(`${p}.expandBracket: ok`, `${p}.defaults: ok`);
    }
    expected.push('error: 1 no_sign_change ok');
    assert.deepEqual(r.stdout.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

// Given wasm/js/README.md, then its TypeScript example compiles and prints the shown lines.
test('the TypeScript example of the README compiles, runs and prints the shown output', () => {
  const dir = stage();
  try {
    const c = tsc(dir);
    assert.equal(c.status, 0, c.stdout + c.stderr);
    const r = run(dir, 'readme-example.js');
    assert.equal(r.status, 0, r.stderr);
    const expected = readmeExample().split('\n').filter(l => /^\s*\/\/ => /.test(l)).map(l => l.replace(/^\s*\/\/ => /, ''));
    assert.ok(expected.length >= 2);
    assert.deepEqual(r.stdout.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

// Given a declaration that does not match the calls of the application, then the build fails.
test('a declaration that does not match the way the application calls the package fails the build', () => {
  for (const mutate of [
    s => s.replace('  brent(f: Fn, a: number, b: number, options?: Options): Root;\n', ''),
    s => s.replace('stop: ', 'stopped: '),
    s => s.replace('export declare class RootsError', 'export declare class RootsErrorX'),
  ]) {
    const dir = stage(mutate);
    try {
      const c = tsc(dir);
      assert.notEqual(c.status, 0, 'tsc must reject the mismatching declaration');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }
});
