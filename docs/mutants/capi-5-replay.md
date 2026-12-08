Mutants not caught before this row: 130; killed by this row: 0; listed as equivalent: 130.

# C library, shared replay helper (`tests/common/replay.rs`), second pass

The C library package compiles `tests/common/replay.rs` through `#[path]` modules
(`capi/src/catalog.rs` and the files of `capi/tests/`). In this package
`env!("CARGO_MANIFEST_DIR")` is `capi/`, so `read_fixture` (line 64) reads
`capi/tests/fixtures/problems.tsv` (or `problems_f32.tsv`), which does not exist, and its
assertion at line 68 always panics. No line after that assertion can run in a test of this
package, and no private function that is called only from there (`num`, `opt`, `ulp`,
`sign_ok`, `check`, `check_evaluations`, the loop of `replay`) can run either.
`Probe::new` and the fields of `Probe` are private, so a test cannot make a `Probe`. No test
of this package can tell these mutants from the real code. The core crate tests (`tests/`,
where the fixtures exist) run these lines. This row may not edit `tests/common/` (AGENTS.md
2.2 and the row limits). A fixture under `capi/tests/` would put fixture values outside the
generator (AGENTS.md 2.1), so this row does not add one.

`capi/tests/mutants_5_replay.rs` pins the fact that every reason below depends on: the
fixture folder of this package does not exist, the folder of the core crate exists, and
`replay` stops at `read_fixture` before it calls the solver. If a person adds
`capi/tests/fixtures/`, that test fails, and this list must be made again.

## Equivalent in this package (line not reachable)

| Location | Mutation | Reason |
|---|---|---|
| tests/common/replay.rs:53 | replace num -> f64 with 0.0 | `num` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:53 | replace num -> f64 with 1.0 | `num` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:53 | replace num -> f64 with -1.0 | `num` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:59 | replace opt -> Option<f64> with None | `opt` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:59 | replace opt -> Option<f64> with Some(0.0) | `opt` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:59 | replace opt -> Option<f64> with Some(1.0) | `opt` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:59 | replace opt -> Option<f64> with Some(-1.0) | `opt` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:59 | replace != with == in opt | `opt` is called only from `read_fixture` after its assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:70 | delete ! in read_fixture | The line runs only after the assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:90 | replace == with != in read_fixture | The line runs only after the assertion at line 68, which always fails in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:141 | replace Probe<'a, T>::value -> T with Default::default() | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:146 | replace Probe<'a, T>::f -> T with Default::default() | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:146 | replace + with - in Probe<'a, T>::f | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:146 | replace + with * in Probe<'a, T>::f | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:153 | replace Probe<'a, T>::d1 -> (T, T) with (Default::default(), Default::default()) | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:161 | replace Probe<'a, T>::d2 -> (T, T, T) with (Default::default(), Default::default(), Default::default()) | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:170 | replace Probe<'a, T>::calls -> u32 with 0 | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:170 | replace Probe<'a, T>::calls -> u32 with 1 | `Probe::new` is private and is called only in `replay` after `read_fixture` (line 303), which panics at line 68 here, so no `Probe` exists in a test of this package. |
| tests/common/replay.rs:200 | replace ulp -> f64 with 0.0 | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:200 | replace ulp -> f64 with 1.0 | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:200 | replace ulp -> f64 with -1.0 | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:200 | replace * with + in ulp | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:200 | replace * with / in ulp | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:201 | replace * with + in ulp | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:201 | replace * with / in ulp | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:205 | replace sign_ok -> bool with true | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:205 | replace sign_ok -> bool with false | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace || with && in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:206 | replace || with && in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:205 | replace == with != in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:206 | replace == with != in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace || with && in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace && with || in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace < with == in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace < with > in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace < with <= in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace > with == in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace > with < in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace > with >= in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace && with || in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace > with == in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace > with < in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace > with >= in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace < with == in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace < with > in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:207 | replace < with <= in sign_ok | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:211 | replace check -> Result<(), String> with Ok(()) | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | delete ! in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | replace && with || in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | replace && with || in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | replace && with || in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | replace && with || in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | replace <= with > in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:213 | replace <= with > in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:217 | replace != with == in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:222 | replace match guard fx != T::ZERO with true in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:222 | replace match guard fx != T::ZERO with false in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:223 | replace match guard !sign_ok(flo, fhi) || !options.converged(lo, hi, x) with true in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:223 | replace match guard !sign_ok(flo, fhi) || !options.converged(lo, hi, x) with false in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | replace match guard !sign_ok(flo, fhi) || !(hi == lo || hi == lo.next_up()) with true in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | replace match guard !sign_ok(flo, fhi) || !(hi == lo || hi == lo.next_up()) with false in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:222 | replace != with == in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:223 | replace || with && in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:223 | delete ! in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:223 | delete ! in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | replace || with && in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | delete ! in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | delete ! in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | replace || with && in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | replace == with != in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:228 | replace == with != in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:236 | replace == with != in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:239 | replace - with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:239 | replace - with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:242 | replace * with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:242 | replace * with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace > with == in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace > with < in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace > with >= in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace - with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace - with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace + with - in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace + with * in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace + with - in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:243 | replace + with * in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace + with - in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace + with * in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace + with - in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace + with * in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace + with - in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace + with * in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace * with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace * with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace * with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace * with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace * with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:255 | replace * with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:256 | replace > with == in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:256 | replace > with < in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:256 | replace > with >= in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:256 | replace - with + in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:256 | replace - with / in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:264 | replace > with == in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:264 | replace > with < in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:264 | replace > with >= in check | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:275 | replace check_evaluations -> Result<(), String> with Ok(()) | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:275 | replace != with == in check_evaluations | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:279 | replace > with == in check_evaluations | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:279 | replace > with < in check_evaluations | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:279 | replace > with >= in check_evaluations | The private function is called only by `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:309 | replace == with != in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:322 | replace && with || in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:321 | replace && with || in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:320 | replace && with || in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:319 | replace && with || in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:318 | replace == with != in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:319 | replace == with != in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:320 | replace == with != in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:321 | replace == with != in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:322 | replace == with != in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:323 | delete ! in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:339 | replace += with -= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:339 | replace += with *= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:342 | replace += with -= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:342 | replace += with *= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:356 | replace += with -= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:356 | replace += with *= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:357 | replace > with == in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:357 | replace > with < in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |
| tests/common/replay.rs:357 | replace > with >= in replay | The line is in the loop of `replay` after `read_fixture` (line 303), which panics at line 68 in this package because `capi/tests/fixtures/` does not exist. |

## How the list was made

`cargo mutants --version` gives 27.1.0, but the session of this row did not have the approval
to run the mutation command of the row, so the command did not run. `tests/common/replay.rs`
did not change after the row ROOTS-CAPI-MUTANTS-4-REPLAY. Thus the 130 missed mutants of the
rerun of that row are the 130 mutants of this row. The count per function: `num` 3, `opt` 5,
`read_fixture` 2, `Probe` 8 (`value` 1, `f` 3, `d1` 1, `d2` 1, `calls` 2), `ulp` 7,
`sign_ok` 21, `check` 59, `check_evaluations` 5, `replay` 20. These counts and lines agree
with the list of the row. A hand change of a line after line 68 cannot change a test result
in this package, because the panic at line 68 comes first.
