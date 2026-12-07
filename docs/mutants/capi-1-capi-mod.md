Mutants not caught before this row: 96; killed by this row: 96; listed as equivalent: 0.

# C library, shared test catalog (`tests/common/mod.rs`)

The C library tests compared the C result with the core result for the same catalog
function, so a fault in the catalog hid in both. `capi/tests/mutants_1_capi_mod.rs` checks
the catalog against the oracle fixture `tests/fixtures/problems.tsv` (route O, no shared
code): the family name and the parameters of each row, strictly opposite signs at the
bracket ends, and a sign change within the fixture `halfwidth` of the oracle root. Extra
tests check the fun7 flat zone bound (`x.abs() < 3.8e-4`, by the sign of zero at
`-3.8e-4`, `-1e-4` and `0.0`) and the rise and the cube growth of fun2 to fun4, which kill
the mutants that keep the root (`1 / (x*x)` to `1 * (x*x)`, `d*d*d` to `d`,
`6 * pow` to `6 / pow`).

## How the count was checked

`cargo mutants` needed an approval that this run did not have, so the step 1 fallback was
used: each of the 96 listed mutants was applied by hand to the file (by its line, column
and operator), the new test file was run, and the file was restored. All 96 made a test
fail. Run the command of step 1 again to confirm with the tool.

## Equivalent mutants

None.

| Location | Mutation | Reason |
|---|---|---|
