Previously uncaught: 75; killed by this row: verification pending; equivalent: verification pending.

The direct tests `toms748::tests::helpers_f64` and `helpers_f32` run the same
algebraic cases with native `to_bits()` comparisons in each precision.

| Helper | Independent expectations exercised |
| --- | --- |
| `secant` | Known line intercepts, reversed points, zero ordinates, equal ordinates, and extrapolation. |
| `inverse_cubic` | The constant term of the inverse cubic `x(y) = 5 + y + y² + y³`, a line, reversed points, extreme rescaling, every pair of repeated ordinates, and the inclusive 32-epsilon cutoff. |
| `quadratic` | A line with zero curvature, Newton's exact first step for `(x - 2)² - 4`, and error halving for `(x - 2)²`. |

The public solver checks also verify exact-zero and tolerance stops, root and
function-value bits, iterations, and evaluations. All expected numbers come from
these exact polynomials; no fixture or generated reference value was edited.

## Mutation verification

Cargo-mutants 27.1.0 reproduced the original 75 misses: 96 mutants tested,
75 missed, 9 caught, 12 unviable, and no timeouts. The unviable mutants use
operations absent from the generic `Float` bounds.

Both runs use the repository's two-worker CPU limit:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-roots \
  -f src/toms748.rs --re ' in (secant|inverse_cubic|quadratic)$' \
  --no-shuffle -j 2 -o target/mutants-toms748-helpers
```

Final mutation results and equivalent-mutant table await verification.
