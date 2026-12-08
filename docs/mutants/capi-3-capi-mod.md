Mutants not caught before this row: 356; killed by this row: 355 (not all confirmed by the tool, see below); listed as equivalent: 1.

# C library, shared test catalog (`tests/common/mod.rs`), third pass

The survivors were in `Problem::f`, `Problem::d1`, `Problem::d2`, `aps02_sum`, `aps13_y`,
`aps15_cut` and in the start points (`x0`) of three catalog builders. The other C library
tests use `f` only through solver results and never use `d1`, `d2` or `x0` against an
independent value. `capi/tests/mutants_3_capi_mod.rs` adds these checks:

- `d1` agrees with a central difference of `f`, and `d2` with a central difference of `d1`,
  at points of the bracket, the start point and points at the fixture root, for every row
  with derivatives. A change in one of the three functions breaks one of the two checks.
- `x0` of every row equals the `x0` column of `tests/fixtures/problems.tsv` (route O).
- Branch ends: f4 (zero at 1, step of 2, slope 0.1), f5 (zero at 1, `f(x) * (1 - x) = 1`),
  f1 to f3 (zero at the integer roots), aps02 (falls to minus infinity on the right of the
  left pole), aps13 (zero value and zero derivatives where `exp(1/x^2)` overflows, with no
  NaN for subnormal `x`), aps14 (flat on the left, zero left slopes at 0), aps15 (rising at
  the root, flat at the right end with the value e - 1.859, never above it).

## How the count was checked

The command of step 1 ran at about 10 mutants a minute for 723 mutants, so it did not end
in this session. Up to `fun_value` line 150 (the first 90 mutants in file order) it
reported no MISSED and no TIMEOUT line. The listed survivors after that point were checked
by hand on a sample (each change applied, the new test file run, the file restored):
`aps15_cut` (`+` to `-`, `*` to `+`), `aps13_y` (`>` to `==`, `==` to `!=`), `aps02_sum`
(`+=` to `-=`), `Problem::d1` aps14 (`<=` to `>`), the aps15 and aps06 start points
(`delete -`, `/` to `*`) and f5 (`==` to `!=`) all made a test fail; `aps13_y` `>` to `>=`
did not. Run the command of step 1 again to confirm the full count with the tool.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `tests/common/mod.rs:374:10` (`aps13_y`) | replace `>` with `>=` | The two differ only for an `x` with `1.0 / (x * x)` exactly equal to `libm::log(f64::MAX)`, and no catalog row or test point hits that value (not proved for every f64). |
