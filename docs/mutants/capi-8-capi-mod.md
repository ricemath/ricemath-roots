Mutants not caught before this row: 1; killed by this row: 1; listed as equivalent: 0.

# C library mutants in `tests/common/mod.rs` (run 8)

The test of this row is in the `#[cfg(test)]` module of `capi/src/catalog.rs`, the only
module of the crate that loads the shared catalog (`tests/common/mod.rs`). The existing test
file `capi/tests/mutants_6_capi_mod.rs` compiles `capi/src/catalog.rs` when the feature
`catalog` is off, so a default-feature mutation run reaches the test. A second test file
that compiles `catalog.rs` again would only run the same tests twice, so this row adds none.

Row 6 listed this mutant as equivalent because with a finite catalog parameter both branches
give the same bits at `x == 0.0` and `x == -0.0`. That is true for catalog parameters, but
`Problem::param` gives NaN when a problem has no parameter, and an infinite parameter makes
`(p0 + 1.0) * 0.0` NaN. With such a parameter the exponential branch gives NaN at zero and
the constant branch gives `-0.859`, so the mutant is not equivalent.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| `tests/common/mod.rs:226:22` (`Problem::f`) | `<` to `<=` | `aps15_zero_is_in_the_exponential_branch` |

## Equivalent

None.
