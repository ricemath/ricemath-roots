import { readFileSync } from 'node:fs';
import { load, RootsError } from './roots.js';

const roots = await load(readFileSync(process.argv[2]));
const cubic = x => x * x * x - 2 * x - 5;
const brent = roots.f64.brent(cubic, 2, 3);
console.log(`brent: root=${brent.root.toPrecision(15)} evaluations=${brent.evaluations} stop=${brent.stop}`);
const itp = roots.f32.itp(cubic, 2, 3);
console.log(`itp_f32: root=${itp.root.toPrecision(6)} evaluations=${itp.evaluations} stop=${itp.stop}`);
const newton = roots.f64.newton(x => [x * x - 2, 2 * x], 0, 2, 1);
console.log(`newton: root=${newton.root.toPrecision(15)} evaluations=${newton.evaluations} stop=${newton.stop}`);
try {
  roots.f64.bisect(x => x * x + 1, -1, 1);
} catch (error) {
  if (!(error instanceof RootsError)) throw error;
  console.log(`bisect: status=${error.status} code=${error.code}`);
}
