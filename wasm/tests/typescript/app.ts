// TypeScript consumer of @ricemath/roots: imports the package by name, as a user does.
// It prints one line per check; consumer.mjs compares the lines with the expected ones.
import { load, RootsError } from '@ricemath/roots';
import type { Bracket, Options, Root, Roots, Solvers } from '@ricemath/roots';

const roots: Roots = await load();
const cubic = (x: number): number => x * x * x - 2 * x - 5;
const options: Options = { xtol: 1e-12, rtol: 1e-12, maxIter: 200 };

function check(name: string, r: Root, expected: number, tol: number): void {
  const ok = Math.abs(r.root - expected) <= tol && r.stop !== 'none';
  console.log(`${name}: ${ok ? 'ok' : 'BAD'}`);
}

function allSolvers(label: string, s: Solvers, tol: number): void {
  const x = 2.0945514815423265;
  for (const name of ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders'] as const) {
    check(`${label}.${name}`, s[name](cubic, 2, 3, options), x, tol);
  }
  const sq = (v: number): [number, number] => [v * v - 2, 2 * v];
  check(`${label}.newton`, s.newton(sq, 0, 2, 1, options), Math.SQRT2, tol);
  const sq2 = (v: number): [number, number, number] => [v * v - 2, 2 * v, 2];
  check(`${label}.halley`, s.halley(sq2, 0, 2, 1, options), Math.SQRT2, tol);
  const b: Bracket = s.expandBracket(cubic, 1, 1.5, 2, 20);
  console.log(`${label}.expandBracket: ${b.fLo * b.fHi <= 0 && b.evaluations > 0 ? 'ok' : 'BAD'}`);
  const d: Required<Options> = s.defaults();
  console.log(`${label}.defaults: ${d.maxIter > 0 ? 'ok' : 'BAD'}`);
}

allSolvers('f64', roots.f64, 1e-9);
// f32 rounds the ends and the values to single precision: the tolerance is wider.
allSolvers('f32', roots.f32, 1e-4);

try {
  roots.f64.bisect((x: number) => x * x + 1, -1, 1);
  console.log('error: BAD');
} catch (error) {
  if (!(error instanceof RootsError)) throw error;
  console.log(`error: ${error.status} ${error.code} ${error.partial === null ? 'ok' : 'BAD'}`);
}
