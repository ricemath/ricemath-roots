Mutants not caught before this row: 9; killed by this row: 7; listed as equivalent: 1 (the other one, `catalog.rs:16` with `Default::default()`, is unviable: it does not compile).

# C library mutants in `tests/common/mod.rs` and `capi/src/catalog.rs`

The tests of this row are in the `#[cfg(test)]` module of `capi/src/catalog.rs`. That module
is the only one of the crate that loads the shared catalog (`tests/common/mod.rs`), so the
tests use it through `super::common`.

`capi/src/lib.rs` line 2 compiles `catalog.rs` only with the feature `catalog`, and the step-1
command builds the default features. So the new test file `capi/tests/mutants_6_capi_mod.rs`
compiles `capi/src/catalog.rs` itself with `#[path]` when the feature is off. The step-1
command then builds the mutated file and runs its tests. When the feature is on, the library
exports the same symbols and runs the same tests as unit tests, and the test file is empty.
A test file cannot load `tests/common/mod.rs` a second time (clippy `duplicate_mod`), which is
why the tests are not in the test file.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| `tests/common/mod.rs:228:29` (`Problem::f`) | `>` to `>=` | `aps15_value_at_the_cut_is_from_the_exponential_branch` |
| `tests/common/mod.rs:342:35` (`Problem::d2`) | `*` to `+` | `aps15_second_derivative_is_the_slope_of_the_first` |
| `tests/common/mod.rs:342:35` (`Problem::d2`) | `*` to `/` | `aps15_second_derivative_is_the_slope_of_the_first` |
| `tests/common/mod.rs:374:10` (`aps13_y`) | `>` to `>=` | `aps13_value_at_the_overflow_bound_is_not_zero` |
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(Vec::new())` | `catalog_len_is_the_length_of_the_shared_catalog` |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `0` | `catalog_len_is_the_length_of_the_shared_catalog` |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `1` | `catalog_len_is_the_length_of_the_shared_catalog` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `tests/common/mod.rs:226:22` (`Problem::f`) | `<` to `<=` | The only new inputs are `x == 0.0` and `x == -0.0`, where the exponential branch gives `exp(0.0) - 1.859`; `libm::exp(0.0)` is exactly 1, and `1.0 - 1.859` is bit-equal to the literal `-0.859` of the first branch. |

## Unviable

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(vec![Default::default()])` | `common::Problem` does not derive `Default` (`tests/common/mod.rs` line 107), so the mutant does not compile now that the step-1 command compiles `catalog.rs`. |
