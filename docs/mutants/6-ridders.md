Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/ridders.rs:130`, `ridders`, direction selection | `f_lo > f_hi` to `f_lo >= f_hi` | `start` supplies finite, nonzero endpoint values with strictly opposite signs, and each midpoint or correction update preserves those signs after returning on zero or rejecting nonfinite values, so `f_lo == f_hi` cannot occur at this comparison. |

`Float` is sealed to `f32` and `f64`; opposite nonzero signs imply unequal
values even for subnormals, and signed zeros return before the comparison.
The endpoint values used for direction selection are the stored function values,
not the normalized values used for the fit.

`tests/mutants_6_ridders.rs` checks the public boundaries of this invariant for
both types: equal nonzero values (including the smallest subnormals and largest
finite magnitudes) return `NoSignChange` after two evaluations; either signed
zero at either endpoint returns `ExactZero` without an iteration and preserves
the value bits. These tests support the invariant; they cannot kill the
equivalent comparison mutation.

The initial cargo-mutants 27.1.0 run tested 54 mutations: 45 caught,
8 unviable, and the one equivalent comparison above missed; no mutation
timed out.
