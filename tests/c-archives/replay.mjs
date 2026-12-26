// Given corrupted or incomplete baseline output, replay must fail before an upload.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {spawnSync} from 'node:child_process';

const [executable, library, inputPath] = process.argv.slice(2);
const input = readFileSync(inputPath, 'utf8');
const run = text => spawnSync(executable, [library], {
  input: text, encoding: 'utf8', timeout: 10000,
});
const good = run(input);
assert.equal(good.error, undefined);
assert.equal(good.status, 0, good.stderr);
assert.match(good.stdout, /3484 calls with equal baseline bits/);
const change = field => input.split('\n').slice(0, 2).join('\n').replace(/^R\tf64\t[^\n]+/m, row => {
  const fields = row.split('\t');
  fields[field] = field === 5
    ? (BigInt(`0x${fields[field]}`) ^ 1n).toString(16)
    : String(Number(fields[field]) + 1);
  return fields.join('\t');
});
for (const bad of [change(5), change(4), change(9), input.replace(/^END\t.*$/m, ''), '']) {
  const result = run(bad);
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, 'corrupt replay must fail');
  assert.match(result.stderr, /replay mismatch/);
  assert.equal(result.stdout, '');
}
console.log('C archive replay rejects changed bits, status, counts and incomplete input');
