// npm package test: build, pack, install the tarball offline, load() with no argument, compare with fixtures.
// Run: node --test wasm/tests/package.mjs   (CARGO_FLAGS adds cargo flags, default "--offline --locked")
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, existsSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createRequire } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const wasmDir = join(here, '..');
const jsDir = join(wasmDir, 'js');
const repo = join(wasmDir, '..');
const manifest = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));

// Oracle root and half width of fixture row fun1.1 (x^3 - 2x - 5 on [2, 3]), read from the fixture file.
const fixture = () => {
  const lines = readFileSync(join(repo, 'tests/fixtures/problems.tsv'), 'utf8').split('\n');
  const header = lines.find(l => l.startsWith('id\t')).split('\t');
  const row = lines.find(l => l.startsWith('fun1.1\t')).split('\t');
  const get = (name) => row[header.indexOf(name)];
  return { a: Number(get('a')), b: Number(get('b')), root: Number(get('root')), halfwidth: Number(get('halfwidth')) };
};
const cubic = x => x * x * x - 2 * x - 5;

const tmp = mkdtempSync(join(tmpdir(), 'ricemath-roots-npm-'));
test.after(() => rmSync(tmp, { recursive: true, force: true }));

test('package.json is publishable and matches the root Cargo.toml', () => {
  assert.equal(manifest.private, undefined);
  assert.equal(manifest.name, '@ricemath/roots');
  const cargo = readFileSync(join(repo, 'Cargo.toml'), 'utf8');
  assert.equal(manifest.version, /^version\s*=\s*"([^"]+)"/m.exec(cargo)[1]);
  for (const f of ['roots.js', 'roots.d.ts', 'roots.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(manifest.files.includes(f), `files lists ${f}`);
  }
});

test('package.json repository, homepage, bugs, keywords match the root Cargo.toml', () => {
  const cargo = readFileSync(join(repo, 'Cargo.toml'), 'utf8');
  const repository = /^repository\s*=\s*"([^"]+)"/m.exec(cargo)[1];
  const version = /^version\s*=\s*"([^"]+)"/m.exec(cargo)[1];
  const cargoKeywords = /^keywords\s*=\s*\[([^\]]*)\]/m.exec(cargo)[1]
    .split(',').map(k => k.trim().replace(/^"|"$/g, ''));
  assert.equal(manifest.repository?.url, 'git+' + repository + '.git', 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(manifest.repository?.directory, 'wasm/js', 'repository.directory must be "wasm/js"');
  assert.ok(typeof manifest.homepage === 'string' && manifest.homepage.startsWith(repository), 'homepage must start with the Cargo.toml repository');
  assert.ok(typeof manifest.bugs?.url === 'string' && manifest.bugs.url.startsWith(repository), 'bugs.url must start with the Cargo.toml repository');
  assert.equal(manifest.version, version, 'version must equal the Cargo.toml version');
  assert.ok(Array.isArray(manifest.keywords), 'keywords must be an array');
  for (const k of [...cargoKeywords, 'webassembly', 'wasm']) {
    assert.ok(manifest.keywords.includes(k), `keywords must include "${k}"`);
  }
});

test('build, pack, install offline, load() with no argument and load(bytes)', async () => {
  const cargoFlags = process.env.CARGO_FLAGS ?? '--offline --locked';
  execFileSync('bash', [join(wasmDir, 'build-npm.sh')], {
    env: { ...process.env, CARGO_FLAGS: cargoFlags }, stdio: ['ignore', 'ignore', 'inherit'],
  });
  for (const f of ['roots.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, f)), `build-npm.sh staged ${f}`);
  }
  const ignored = execFileSync('git', ['check-ignore', 'roots.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'],
    { cwd: jsDir, encoding: 'utf8' }).trim().split('\n');
  assert.equal(ignored.length, 4, 'staged files are git-ignored');

  const [packed] = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
    { cwd: jsDir, encoding: 'utf8' }));
  const listed = packed.files.map(f => f.path).sort();
  assert.ok(listed.includes('roots.wasm'), 'tarball lists roots.wasm');
  const allowed = new Set([...manifest.files, 'package.json']);
  assert.deepEqual(listed.filter(f => !allowed.has(f)), [], 'no file outside "files"');
  assert.deepEqual(listed, [...allowed].sort(), 'every file of "files" is packed');
  for (const f of listed) {
    const text = readFileSync(join(jsDir, f), 'latin1');
    assert.ok(!text.includes('ricemath-roots-rust'), `packed file ${f} must not contain "ricemath-roots-rust"`);
  }

  const project = join(tmp, 'project');
  mkdirSync(project);
  writeFileSync(join(project, 'package.json'), '{"private": true, "type": "module"}\n');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(tmp, packed.filename)], { cwd: project, stdio: ['ignore', 'ignore', 'inherit'] });

  const entry = createRequire(join(project, 'index.js')).resolve('@ricemath/roots');
  assert.ok(entry.startsWith(join(project, 'node_modules')), 'resolved from the installed tarball');
  const pkg = await import(pathToFileURL(entry).href);
  const { a, b, root, halfwidth } = fixture();

  // Tolerances of route X in the fixture header: xtol = 5e-324, rtol = 4 eps, maxiter = 2000.
  const tight = { xtol: Number.MIN_VALUE, rtol: 4 * Number.EPSILON, maxIter: 2000 };
  const fromFile = await pkg.load();
  const r = fromFile.f64.brent(cubic, a, b, tight);
  assert.ok(Math.abs(r.root - root) <= halfwidth, `brent root ${r.root} within ${halfwidth} of ${root}`);

  const fromBytes = await pkg.load(readFileSync(join(dirname(entry), 'roots.wasm')));
  const s = fromBytes.f64.brent(cubic, a, b, tight);
  assert.equal(Object.is(s.root, r.root), true, 'load(bytes) gives the same bits');
  assert.equal(s.evaluations, r.evaluations);
});
