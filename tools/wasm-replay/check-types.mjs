import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const repo = new URL('../../', import.meta.url);
const read = path => readFile(new URL(path, repo), 'utf8');

function equalNames(label, declared, actual) {
  const missing = actual.filter(name => !declared.includes(name));
  const extra = declared.filter(name => !actual.includes(name));
  assert.deepEqual([...declared].sort(), [...actual].sort(),
    `${label}: missing [${missing.join(', ')}]; unexpected [${extra.join(', ')}]`);
}

async function main() {
  assert.equal(process.argv.length, 3,
    'usage: node tools/wasm-replay/check-types.mjs <path of the .wasm file>');
  const source = await read('wasm/js/roots.js');
  assert.ok(!/^export\s+(?:\{|default\b)/m.test(source),
    'roots.js: export { and export default are not supported');
  const values = [...source.matchAll(
    /^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm,
  )].map(match => match[1]);
  const wrapper = await import(new URL('wasm/js/roots.js', repo));
  equalNames('roots.js value exports', values, Object.keys(wrapper));

  const types = await read('wasm/js/roots.d.ts');
  const declarations = [...types.matchAll(
    /^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm,
  )];
  const valueDeclarations = declarations
    .filter(match => ['function', 'const', 'let', 'class'].includes(match[1]))
    .map(match => match[2]);
  equalNames('roots.d.ts value declarations', valueDeclarations, values);

  function members(name) {
    const body = types.match(new RegExp(`^export interface ${name} \\{([^]*?)^\\}`, 'm'));
    assert.ok(body, `roots.d.ts: missing interface ${name}`);
    return [...body[1].matchAll(/^\s*([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)]
      .map(match => match[1]);
  }
  const roots = await wrapper.load(await readFile(process.argv[2]));
  const solverMembers = members('Solvers');
  const rootMembers = members('Roots');
  equalNames('Solvers vs f64', solverMembers, Object.keys(roots.f64));
  equalNames('Solvers vs f32', solverMembers, Object.keys(roots.f32));
  equalNames('Roots', rootMembers, Object.keys(roots));

  const pkg = JSON.parse(await read('wasm/js/package.json'));
  assert.ok(!Object.hasOwn(pkg, 'private'), 'package.json: private is forbidden (published as @ricemath/roots)');
  assert.equal(pkg.name, '@ricemath/roots', 'package.json: incorrect name');
  assert.equal(pkg.type, 'module', 'package.json: type must be module');
  assert.ok(!Object.hasOwn(pkg, 'dependencies'), 'package.json: dependencies field is forbidden');
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ` +
    `${2 * solverMembers.length + rootMembers.length} members match`);
}

try {
  await main();
} catch (error) {
  console.error(`types check: ${error.message}`);
  process.exitCode = 1;
}
