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
const quadratic = roots.quadraticRoots(1, -3, 2);
console.log(`quadratic: re=${quadratic.re.join(' ')} im=${quadratic.im.join(' ')}`);
const poly = roots.polynomialRoots([5, 2, 1]);
console.log(`polynomial: re=${poly.re.map(v => v.toFixed(6)).join(' ')} im=${poly.im.map(v => v.toFixed(6)).join(' ')}`);
const real = roots.realRoots([-6, 11, -6, 1]);
console.log(`real_roots: count=${roots.countRealRoots([-6, 11, -6, 1])} roots=${real.map(r => r.root.toFixed(6)).join(' ')}`);
