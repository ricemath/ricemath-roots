Mutants not caught before this row: 9; killed by this row: 4; listed as equivalent: 1 (the other 4 are in `capi/src/catalog.rs` and the step-1 command cannot reach them: they are caught or unviable when the feature `catalog` is on, see below).

# C library mutants in `tests/common/mod.rs` and `capi/src/catalog.rs`

The tests of this row are in `capi/tests/mutants_6_capi_mod.rs`. That file includes the shared
catalog with `#[path = "../../tests/common/mod.rs"]`, the same way as
`capi/tests/mutants_3_capi_mod.rs` does. The tests run with the default features, so the step-1 command reaches them.

## Result of the step-1 command

`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-roots-capi -f capi/src/../../tests/common/mod.rs -f capi/src/catalog.rs --no-shuffle -j 4 -o target/mutants-capi-6`
gives at the head of this row: 727 mutants, 717 caught, 5 unviable, 5 missed (before this row: 9 missed).

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| `tests/common/mod.rs:228:29` (`Problem::f`) | `>` to `>=` | `aps15_value_at_the_cut_is_from_the_exponential_branch` |
| `tests/common/mod.rs:342:35` (`Problem::d2`) | `*` to `+` | `aps15_second_derivative_is_the_slope_of_the_first` |
| `tests/common/mod.rs:342:35` (`Problem::d2`) | `*` to `/` | `aps15_second_derivative_is_the_slope_of_the_first` |
| `tests/common/mod.rs:374:10` (`aps13_y`) | `>` to `>=` | `aps13_value_at_the_overflow_bound_is_not_zero` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `tests/common/mod.rs:226:22` (`Problem::f`) | `<` to `<=` | The only new inputs are `x == 0.0` and `x == -0.0`, where the exponential branch gives `exp(0.0) - 1.859`; `libm::exp(0.0)` is exactly 1, and `1.0 - 1.859` is bit-equal to the literal `-0.859` of the first branch. |

## Not reached by the step-1 command (`capi/src/catalog.rs`)

`capi/src/lib.rs` line 2 compiles the module `catalog` only with the feature `catalog`.
The step-1 command builds the default features, so no test can reach these 4 mutants, and they
stay MISSED. They are not equivalent. With
`cargo mutants ... --features catalog`, the same run gives 720 caught, 6 unviable and 1 missed
(`mod.rs:226`, equivalent above). The tests of `capi/tests/mutants_2_catalog.rs` catch these mutants (see `docs/mutants/capi-2-catalog.md`).

| Location | Mutation | Reason it is MISSED by the step-1 command | With `--features catalog` |
|---|---|---|---|
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(Vec::new())` | The module is not compiled without the feature `catalog`. | caught by `catalog_len_is_more_than_one_and_stable` |
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(vec![Default::default()])` | The module is not compiled without the feature `catalog`. | unviable: `common::Problem` does not derive `Default` (`tests/common/mod.rs` line 107) |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `0` | The module is not compiled without the feature `catalog`. | caught by `catalog_len_is_more_than_one_and_stable` |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `1` | The module is not compiled without the feature `catalog`. | caught by `catalog_len_is_more_than_one_and_stable` |
