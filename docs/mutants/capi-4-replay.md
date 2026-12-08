Mutants not caught before this row: 142; killed by this row: 12; listed as equivalent: 130.

# C library, shared replay helper (`tests/common/replay.rs`)

The C library package compiles `tests/common/replay.rs` through `#[path]` modules
(`capi/src/catalog.rs` and the files of `capi/tests/`). In this package
`env!("CARGO_MANIFEST_DIR")` is `capi/`, so `read_fixture` (line 64) looks for
`capi/tests/fixtures/problems.tsv`, which does not exist, and its assertion at line 68
always panics. Every line after that assertion, and every function called only from
there (`num`, `opt`, `Probe`, `ulp`, `sign_ok`, `check`, `check_evaluations` and the loop
of `replay`), cannot run in a test of this package, so no test here can tell those
mutants from the real code. The core crate tests (`tests/`, where the fixtures exist)
run these lines; the C library row may not edit `tests/common/` (AGENTS.md 2.2).

## Killed by `capi/tests/mutants_4_replay.rs`

| Location | Mutation | Test |
|---|---|---|
| replay.rs:64 | replace read_fixture -> Vec<Row> with vec![] | `replay_stops_at_the_missing_f64_fixture_file`, `replay_stops_at_the_missing_f32_fixture_file` (panic text names the file of the type and the read error) |
| replay.rs:189 | replace bisection_bound -> u32 with 0 | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:189 | replace bisection_bound -> u32 with 1 | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:190 | replace - with + in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:190 | replace - with / in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:191 | replace / with % in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:191 | replace / with * in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:194 | replace >= with < in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:196 | replace + with - in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:196 | replace + with * in bisection_bound | `bisection_bound_*` (exact bound `2 + k` for a width of `xtol * 2^k`, empty and NaN brackets, core `bisect` counts) |
| replay.rs:298 | replace replay -> Report with Default::default() | `replay_stops_at_the_missing_f64_fixture_file`, `replay_stops_at_the_missing_f32_fixture_file` (panic text names the file of the type and the read error) |
| replay.rs:298 | replace == with != in replay | `replay_stops_at_the_missing_f64_fixture_file`, `replay_stops_at_the_missing_f32_fixture_file` (panic text names the file of the type and the read error) |

## Equivalent in this package (line not reachable)

| Location | Mutation | Reason |
|---|---|---|
| replay.rs:53 | replace num -> f64 with 0.0 | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:53 | replace num -> f64 with 1.0 | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:53 | replace num -> f64 with -1.0 | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:59 | replace opt -> Option<f64> with None | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:59 | replace opt -> Option<f64> with Some(0.0) | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:59 | replace opt -> Option<f64> with Some(1.0) | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:59 | replace opt -> Option<f64> with Some(-1.0) | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:59 | replace != with == in opt | `num` and `opt` are called only from `read_fixture` after its assertion at line 68, which always fails here because `capi/tests/fixtures/` does not exist. |
| replay.rs:70 | delete ! in read_fixture | The line runs only after the assertion at line 68, which always fails in this package because `CARGO_MANIFEST_DIR/tests/fixtures/` does not exist. |
| replay.rs:90 | replace == with != in read_fixture | The line runs only after the assertion at line 68, which always fails in this package because `CARGO_MANIFEST_DIR/tests/fixtures/` does not exist. |
| replay.rs:141 | replace Probe<'a, T>::value -> T with Default::default() | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:146 | replace Probe<'a, T>::f -> T with Default::default() | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:146 | replace + with - in Probe<'a, T>::f | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:146 | replace + with * in Probe<'a, T>::f | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:153 | replace Probe<'a, T>::d1 -> (T, T) with (Default::default(), Default::default()) | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:161 | replace Probe<'a, T>::d2 -> (T, T, T) with (Default::default(), Default::default(), Default::default()) | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:170 | replace Probe<'a, T>::calls -> u32 with 0 | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:170 | replace Probe<'a, T>::calls -> u32 with 1 | `Probe::new` is private and its only caller is `replay` after `read_fixture`, which panics at line 68 in this package, so no `Probe` exists in a test. |
| replay.rs:200 | replace ulp -> f64 with 0.0 | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:200 | replace ulp -> f64 with 1.0 | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:200 | replace ulp -> f64 with -1.0 | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:200 | replace * with + in ulp | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:200 | replace * with / in ulp | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:201 | replace * with + in ulp | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:201 | replace * with / in ulp | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:205 | replace sign_ok -> bool with true | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:205 | replace sign_ok -> bool with false | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace || with && in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:206 | replace || with && in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:205 | replace == with != in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:206 | replace == with != in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace || with && in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace && with || in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace < with == in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace < with > in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace < with <= in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace > with == in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace > with < in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace > with >= in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace && with || in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace > with == in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace > with < in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace > with >= in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace < with == in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace < with > in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:207 | replace < with <= in sign_ok | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:211 | replace check -> Result<(), String> with Ok(()) | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | delete ! in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | replace && with || in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | replace && with || in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | replace && with || in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | replace && with || in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | replace <= with > in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:213 | replace <= with > in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:217 | replace != with == in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:222 | replace match guard fx != T::ZERO with true in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:222 | replace match guard fx != T::ZERO with false in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:223 | replace match guard !sign_ok(flo, fhi) || !options.converged(lo, hi, x) with true in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:223 | replace match guard !sign_ok(flo, fhi) || !options.converged(lo, hi, x) with false in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | replace match guard !sign_ok(flo, fhi) || !(hi == lo || hi == lo.next_up()) with true in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | replace match guard !sign_ok(flo, fhi) || !(hi == lo || hi == lo.next_up()) with false in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:222 | replace != with == in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:223 | replace || with && in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:223 | delete ! in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:223 | delete ! in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | replace || with && in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | delete ! in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | delete ! in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | replace || with && in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | replace == with != in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:228 | replace == with != in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:236 | replace == with != in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:239 | replace - with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:239 | replace - with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:242 | replace * with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:242 | replace * with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace > with == in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace > with < in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace > with >= in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace - with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace - with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace + with - in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace + with * in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace + with - in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:243 | replace + with * in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace + with - in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace + with * in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace + with - in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace + with * in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace + with - in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace + with * in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace * with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace * with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace * with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace * with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace * with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:255 | replace * with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:256 | replace > with == in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:256 | replace > with < in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:256 | replace > with >= in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:256 | replace - with + in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:256 | replace - with / in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:264 | replace > with == in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:264 | replace > with < in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:264 | replace > with >= in check | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:275 | replace check_evaluations -> Result<(), String> with Ok(()) | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:275 | replace != with == in check_evaluations | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:279 | replace > with == in check_evaluations | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:279 | replace > with < in check_evaluations | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:279 | replace > with >= in check_evaluations | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:309 | replace == with != in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:322 | replace && with || in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:321 | replace && with || in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:320 | replace && with || in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:319 | replace && with || in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:318 | replace == with != in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:319 | replace == with != in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:320 | replace == with != in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:321 | replace == with != in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:322 | replace == with != in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:323 | delete ! in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:339 | replace += with -= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:339 | replace += with *= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:342 | replace += with -= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:342 | replace += with *= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:356 | replace += with -= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:356 | replace += with *= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:357 | replace > with == in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:357 | replace > with < in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |
| replay.rs:357 | replace > with >= in replay | Only `replay` calls this line, after `read_fixture` at line 303, and `read_fixture` panics at line 68 in this package (no `capi/tests/fixtures/`). |

The mutant `replace read_fixture -> Vec<Row> with vec![Default::default()]` does not
compile (`Row` has no `Default`), so it is not in the count of 142.

## How the count was checked

`cargo mutants -p ricemath-roots-capi -f capi/src/../../tests/common/replay.rs --no-shuffle
-j 4 -o target/mutants-capi-4` was run again with the new tests: 143 mutants, 12 caught (the
12 of the first table), 130 missed (the 130 of the second table), 1 unviable, 0 timeouts.
