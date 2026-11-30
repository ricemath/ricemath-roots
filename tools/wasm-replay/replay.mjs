// Compare core reference records against the module through the public wrapper.
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, RootsError } from '../../wasm/js/roots.js';

const roots = await load(await readFile(process.argv[2]));
const ex = roots.exports;
const view = new DataView(new ArrayBuffer(8));
const bits = (x, type) => {
  if (type === 'f64') {
    view.setFloat64(0, x);
    return view.getBigUint64(0).toString(16).padStart(16, '0');
  }
  view.setFloat32(0, x);
  return view.getUint32(0).toString(16).padStart(8, '0');
};
const number = (hex, type = 'f64') => {
  if (type === 'f64') {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  }
  view.setUint32(0, parseInt(hex, 16));
  return view.getFloat32(0);
};
const arithmetic = {
  f1: x => x * (x - 1.0),
  f2: x => x * x - 1.0,
  f3: x => x * (x - 1.0) * (x - 2.0) * (x - 3.0),
  f4: x => x > 1.0 ? 1.0 + 0.1 * x : x < 1.0 ? -1.0 + 0.1 * x : 0.0,
  f5: x => x !== 1.0 ? 1.0 / (1.0 - x) : 0.0,
  aps07: (x, n) => (1.0 + (1.0 - n) * (1.0 - n)) * x - (1.0 - n * x) * (1.0 - n * x),
  aps11: (x, n) => (n * x - 1.0) / ((n - 1.0) * x),
  fun1: x => x * x * x - 2.0 * x - 5.0,
  fun2: x => 1.0 - 1.0 / (x * x),
  fun3: x => { const d = x - 3.0; return d * d * d; },
};
const methods = ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley', 'expandBracket'];
const problems = new Map();
const calls = new Set();
const differences = [];
let count = 0, jsCount = 0, end;
function check(ok, message) {
  if (!ok) differences.push(message);
}
check(ex.rm_roots_wasm_catalog_len() === 204, 'catalog length');
for (const index of [204, 0xffffffff]) {
  check(ex.rm_roots_wasm_catalog_eval(index, 0) === 1, 'invalid catalog index status');
  check(new Float64Array(ex.memory.buffer, ex.rm_roots_wasm_catalog_out_ptr(), 3)
    .every(Number.isNaN), 'invalid catalog index outputs');
}
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  const fields = line.split('\t');
  const [tag, type, index] = fields;
  if (tag === 'P') {
    if (fields.length !== 8 || problems.has(type)) throw new Error('invalid P record');
    problems.set(type, { id: fields[2], family: fields[3], a: number(fields[4]), b: number(fields[5]),
      x0: fields[6] === '-' ? undefined : number(fields[6]),
      params: fields[7] === '-' ? [] : fields[7].split(',').map(x => number(x)) });
    continue;
  }
  if (tag === 'END') {
    if (end !== undefined || fields.length !== 2) throw new Error('invalid END record');
    end = Number(type);
    continue;
  }
  if (end !== undefined || !['R', 'E'].includes(tag) || !['f64', 'f32'].includes(type)
      || fields.length !== (tag === 'R' ? 12 : 11)) throw new Error('invalid result record');
  const p = problems.get(index);
  if (!p) throw new Error(`unknown problem ${index}`);
  const expansion = tag === 'E';
  const method = expansion ? 'expandBracket' : fields[3];
  if (!methods.includes(method)) throw new Error(`unknown method ${method}`);
  const derivatives = method === 'newton' || method === 'halley';
  const rounded = x => type === 'f32' ? Math.fround(x) : x;
  const a = expansion ? number(fields[3], type) : rounded(p.a);
  const b = expansion ? number(fields[4], type) : rounded(p.b);
  const expectedStatus = Number(fields[expansion ? 5 : 4]);
  const expected = fields.slice(expansion ? 6 : 5);
  const catalog = x => {
    if (ex.rm_roots_wasm_catalog_eval(Number(index), x) !== 0) throw new Error('catalog evaluation failed');
    const o = new Float64Array(ex.memory.buffer, ex.rm_roots_wasm_catalog_out_ptr(), 3);
    return derivatives ? [o[0], o[1], o[2]] : o[0];
  };
  function compare(callback, kind) {
    let status = 0, result;
    try {
      result = expansion ? roots[type].expandBracket(callback, a, b, 2, 60)
        : derivatives ? roots[type][method](callback, a, b, rounded(p.x0))
        : roots[type][method](callback, a, b);
    } catch (e) {
      if (!(e instanceof RootsError)) throw e;
      status = e.status;
      result = e.partial;
    }
    const label = `${p.id} ${method} ${type} ${kind}`;
    check(status === expectedStatus, `${label}: status ${status} != ${expectedStatus}`);
    if (status !== expectedStatus || (status !== 0 && status !== 4)) return;
    const keys = expansion ? ['lo', 'hi', 'fLo', 'fHi', 'evaluations']
      : ['root', 'value', 'lo', 'hi', 'iterations', 'evaluations', 'stop'];
    keys.forEach((key, i) => {
      const actual = key === 'stop' ? String(['none', 'exact_zero', 'tolerance', 'no_progress'].indexOf(result[key]))
        : ['iterations', 'evaluations'].includes(key) ? String(result[key])
        : key === 'value' && status === 4 && Number.isNaN(result[key]) ? 'nan' : bits(result[key], type);
      check(actual === expected[i], `${label}: ${key} ${actual} != ${expected[i]}`);
    });
  }
  compare(catalog, 'catalog');
  calls.add(`${type} ${method}`);
  count++;
  if (!derivatives && arithmetic[p.family]) {
    compare(x => arithmetic[p.family](x, p.params[0]), 'JavaScript');
    jsCount++;
  }
}
check(problems.size === 204, `P count ${problems.size} != 204`);
check(end === count, `END ${end} != ${count}`);
for (const type of ['f64', 'f32']) for (const method of methods)
  check(calls.has(`${type} ${method}`), `missing ${type} ${method}`);
check(jsCount > 0, 'no JavaScript calls');
if (differences.length) {
  console.error(differences.slice(0, 20).join('\n'));
  console.error(`wasm replay: ${differences.length} differences`);
  process.exitCode = 1;
} else {
  console.log(`wasm replay: ${count} catalog calls and ${jsCount} JavaScript calls with equal bits (f64 and f32)`);
}
