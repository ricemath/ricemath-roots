Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/ridders.rs:162`, `correction`, `f_lo > f_hi` (formerly line 130 in `ridders`) | `>` to `>=` | `start` admits only finite nonzero endpoint values of opposite signs, and both bracket updates preserve those signs after returning on zero or nonfinite evaluations, so `f_lo == f_hi` is unreachable at this comparison. |

The equality boundary tests in `tests/mutants_8_ridders.rs` check both float
types: equal nonzero endpoint values return `NoSignChange` after two calls,
and either signed zero at either endpoint returns `ExactZero` before the
correction, preserving the zero's sign and the evaluation count.

Both sweeps with cargo-mutants 27.1.0 produced the same result: 55 mutants
tested, 45 caught, 9 unviable, 1 missed, and no timeouts; the sole missed
mutation is the equivalent comparison listed above.
