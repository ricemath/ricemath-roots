Mutants not caught before this row: 4; killed by this row: 3 (with `--features catalog`); listed as equivalent: 0 (1 unviable, 4 still reported MISSED by the step-1 command, see below).

# C library mutants in `capi/src/catalog.rs`

The module `catalog` exists only when the package feature `catalog` is on (`capi/src/lib.rs`
line 2: `#[cfg(feature = "catalog")]`). The tests of this row are in
`capi/tests/mutants_2_catalog.rs` and have `#![cfg(feature = "catalog")]` for the same reason.

## Result with the feature on

`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-roots-capi -f capi/src/catalog.rs --no-shuffle -j 4 --features catalog`
gives: 4 mutants, 3 caught, 1 unviable, 0 missed.

| Location | Mutation | Result | Reason |
|---|---|---|---|
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(Vec::new())` | caught | `catalog_len_is_the_count_of_the_shared_catalog` expects the count of `common::catalog()`, which is more than one. |
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(vec![Default::default()])` | unviable | `common::Problem` derives only `Clone, Debug, PartialEq` (`tests/common/mod.rs` line 107), so `Default::default()` does not compile. |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `0` | caught | `catalog_len_is_the_count_of_the_shared_catalog` expects the count of `common::catalog()`. |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `1` | caught | `catalog_len_is_the_count_of_the_shared_catalog` expects a count of more than one. |

## Result of the step-1 command (feature off)

The step-1 command (`cargo mutants -p ricemath-roots-capi -f capi/src/catalog.rs --no-shuffle -j 4 -o target/mutants-capi-2`)
builds the package with its default features, so `catalog.rs` is not compiled and no test can
reach it. It still reports all 4 mutants as MISSED after this row. These are not equivalent
mutants: each one is caught or unviable when the feature is on (table above).

| Location | Mutation | Reason it is MISSED by the step-1 command |
|---|---|---|
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(Vec::new())` | `capi/src/lib.rs` line 2 compiles the module only with feature `catalog`, which the command does not turn on. |
| `capi/src/catalog.rs:16:5` (`catalog`) | `Vec::leak(vec![Default::default()])` | Same: the module is not compiled, so the mutant that does not compile is not seen. |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `0` | Same: the module is not compiled without feature `catalog`. |
| `capi/src/catalog.rs:22:5` (`rm_roots_catalog_len`) | return `1` | Same: the module is not compiled without feature `catalog`. |

To see the tests catch them, add `--features catalog` to the command. A configuration file
that turns the feature on for cargo-mutants is outside the file set of this row.
