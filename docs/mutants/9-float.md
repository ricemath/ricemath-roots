Previously uncaught: 3; killed by this row: 3; equivalent: 0.

| Location | Mutation | Killed by |
| --- | --- | --- |
| `src/float.rs:50:24`, `min`, `b < a` | `<` to `<=` | `float::tests::min_and_max_keep_first_argument_on_signed_zero_ties` |
| `src/float.rs:56:24`, `max`, `b > a` | `>` to `>=` | `float::tests::min_and_max_keep_first_argument_on_signed_zero_ties` |
| `src/float.rs:72:23`, `opposite_signs`, `b > T::ZERO` | `>` to `>=` | `float::tests::opposite_signs_is_false_for_negative_and_zero` |

The functions are `pub(crate)`, so the tests are in the `#[cfg(test)]` module of
`src/float.rs`, and no file `tests/mutants_9_float.rs` was needed.

`min` and `max` are only different from their mutants when `a == b`. The only
equal values with different bits are `+0.0` and `-0.0`. The real code returns
`a` for a tie; each mutant returns `b`. The test compares the result bits for
`f32` and `f64`.

`opposite_signs(-1.0, 0.0)` is false with the real code, because zero has no
sign. The mutant `b >= T::ZERO` makes it true. The test checks both signed zeros
for `f32` and `f64`.

No mutant is equivalent, so the list of equivalent mutants is empty. The sweep with
cargo-mutants 27.1.0 after this row: 38 mutants tested, 38 caught, 0 missed, 0 timeouts.
