# Ada library ricemath_roots

The `ada/` directory provides every root solver in Ada 2022, generic over the
floating-point type. The library allocates nothing and has no dependency.

## Status

| Part | Content | State |
|---|---|---|
| 1 | Alire crate, options and shared types | done |
| 2 | Floating operations | done |
| 3 | Fixture reader and AUnit replay | done |
| 4 | Bisect and error images | done |
| 5 | Brent and libm logarithms | done |
| 6 | Ridders and Chandrupatla | done |
| 7 | ITP and TOMS748 | done |
| 8 | Newton, Halley and Expand_Bracket | done |
| 9 | This document, checked example and README entry | done |
| 10 | Thin C binding | planned |

## Use

Use GNAT with Ada 2022 support and `gprbuild`. The crate is not in the Alire
index. From an Alire application, use a clone:

```sh
alr with ricemath_roots --use=<path to ada/>
```

For a GPR project, put `ada/` on `GPR_PROJECT_PATH` and import the library:

```ada
with "ricemath_roots.gpr";
```

Build the standalone example from the repository root:

```sh
gprbuild -P ada/examples/examples.gpr -p -j2
ada/build/examples/example
```

The library needs no external Ada package. AUnit is needed only for its tests.

## API

| Rust | Ada |
|---|---|
| `bisect` | `Bisect` |
| `brent` | `Brent` |
| `toms748` | `TOMS748` |
| `chandrupatla` | `Chandrupatla` |
| `itp` | `ITP` |
| `ridders` | `Ridders` |
| `newton` | `Newton` |
| `halley` | `Halley` |
| `expand_bracket` | `Expand_Bracket` |
| `Float` | Generic formal `type Real is digits <>` |
| `Options`, `Options::default()` | `Options`, `Default_Options` |
| `Root` | `Root_Info` |
| `Bracket` | `Bracket_Info` |
| `Result<Root, Error>` | `Root_Outcome` |
| `Result<Bracket, Error>` | `Bracket_Outcome` |
| `Stop` | `Stop_Reason` |
| `Stop::ExactZero` | `Exact_Zero` |
| `Stop::Tolerance` | `Tolerance` |
| `Stop::NoProgress` | `No_Progress` |
| `Error` | `Error_Info`, discriminated by `Error_Status` |
| `Error::NoSignChange` | `No_Sign_Change` |
| `Error::NonFiniteValue` | `Non_Finite_Value` |
| `Error::InvalidInput` | `Invalid_Input` with an `Invalid_Reason` |
| `Error::IterationLimit` | `Iteration_Limit` |

`Ricemath_Roots.Generic_Roots` is generic over `type Real is digits <>`.
The supplied instances are `Ricemath_Roots.Long_Float_Roots` and
`Ricemath_Roots.Float_Roots`, called `Long_Float_Roots` and `Float_Roots` below.
They use the predefined `Long_Float` and `Float` types. On GNAT targets where
these are binary64 and binary32, they correspond to Rust `f64` and `f32`.

Each solver is itself generic over a callback. Declare a nested function and
instantiate the solver in its enclosing scope to retain local state. In the
[complete example](../ada/examples/example.adb), `F` increments the local
`Calls` counter and `function Brent is new R.Brent (F);` binds it to the solver.
No access value or global callback state is needed.

The six bracketing solvers take `(A, B, O)`; `O` defaults to `Default_Options`.
Newton takes `(A, B, X0, O)` and a procedure
`F (X : Real; Value, D1 : out Real)`. Halley uses the same arguments and adds
`D2 : out Real` to the callback. One callback call counts as one evaluation.
`Expand_Bracket` takes `(A, B, Factor, Max_Steps)` and returns a bracket.
Endpoints may be in either order. Supply a continuous function with a sign
change or endpoint zero; poles inside the bracket remain the caller's concern.

`Options` has `Xtol`, `Rtol` and `Max_Iter`. Defaults are `2e-12`,
`4 * Real'Model_Epsilon` and `100`. Tolerances must be finite and nonnegative;
`Max_Iter` must be positive. The tolerance rule is
`abs (Hi - Lo) <= Xtol + Rtol * abs (Root)`.
`Root_Info` contains `Root`, `Value`, `Lo`, `Hi`, `Iterations`, `Evaluations`
and `Stop`. `Bracket_Info` contains `Lo`, `Hi`, `F_Lo`, `F_Hi` and `Evaluations`.
Counts use `Interfaces.Unsigned_32`.

## Errors

`Root_Outcome` and `Bracket_Outcome` have a `Status_Kind` discriminant `Status`.
Check `Status = Ok` before selecting `Root` or `Bracket`; otherwise select
`Error`. An incorrect variant selection raises `Constraint_Error`.
`Error_Info` contains the data of the corresponding Rust error:

- `No_Sign_Change`: `Lo`, `Hi`, `F_Lo`, `F_Hi`.
- `Non_Finite_Value`: `X`, `Value` (NaN or infinity).
- `Invalid_Input`: `Reason`, an `Invalid_Reason`; `Ricemath_Roots.Text` gives its text.
- `Iteration_Limit`: `Best`, `Last_Lo`, `Last_Hi`, `Iterations`, `Evaluations`.

Instantiate the generic child `R.Images` (with a context clause for
`Ricemath_Roots.Generic_Roots.Images`) and call `Images.Image (Result.Error)`.
`Image` gives the Rust error text. These failures return records rather than
raising exceptions. Callback exceptions propagate to the caller.
Newton and Halley reject a nonfinite or out-of-bracket start. Nonfinite
function values return errors; unusable derivatives trigger safeguarded bisection.
Expansion requires a finite factor greater than one and rejects overflowing ends.

## Contracts and SPARK

The `Post` of each of `Bisect`, `Brent`, `Ridders`, `Chandrupatla`, `ITP`,
`TOMS748`, `Newton` and `Halley` states that an `Ok` result has
`Lo <= Root <= Hi` and `Iterations <= O.Max_Iter`.
The `Post` of `Expand_Bracket` states that success has an endpoint zero or
opposite signs, and at most `2 + 2 * Max_Steps` evaluations (using wide
arithmetic for the bound). Assertions are enabled by `-gnata`.

There are currently no `Pre` aspects. Input ranges are checked inside the
operations so that invalid tolerances, bracket ends, factors and starting
points keep their error results instead of failing a precondition. The
`Error_Status` subtype excludes `Ok`; record discriminants protect variant access.

`Ricemath_Roots`, the enumeration and reason-text unit, is `SPARK_Mode => On`.
The gate proves SPARK units at silver level with
`gnatprove --level=2 --mode=silver`. `Generic_Roots` and its solver subunits,
`Generic_Roots.Float_Ops`, `Generic_Roots.Images`, `Libm_Log2` and the supplied
instances are `SPARK_Mode => Off`. SPARK models floats without NaN and infinities,
which this API handles as Rust does. The tests and example are also Off because
of I/O, stateful callbacks and AUnit access values. The solvers are checked by
runtime contracts and fixture replay, rather than a SPARK proof.

`-gnatVa` enables validity checks; `-gnatVF` excludes floating-point validity
checks so that NaN and infinities can reach the API's explicit checks rather
than being rejected before an error record can be returned.

## Results and bits

`Sqrt`, `Ceiling`, `Floor` and `Copy_Sign` are exact or correctly rounded on the
supported GNAT IEEE targets, matching the libm operations used by Rust.
`Log2` and `Log2f` in `Ricemath_Roots.Libm_Log2` are ported from libm 0.2.16;
using another logarithm could change a solver decision.
The compiler switch `-ffp-contract=off` prevents a product and sum from being
fused, preserving separate rounding as in the Rust implementation.

The user's function is the user's: its math library and evaluation order can
change the last bits. Bit agreement assumes matching floating representations
and matching callback results, and is checked for both supplied instances.

## Lint and tests

The Ada steps of `tools/gate.sh` run:

- `gprbuild -P ada/ricemath_roots.gpr -p -j2` with `-gnat2022`,
  `-gnatwa`, `-gnatwe`, `-gnatVa`, `-gnatVF`, `-gnata`,
  `-gnaty3abcefhiklmnoOprsStux`, `-ffp-contract=off` and `-O1`.
- `gnatformat --check` on the library project.
- `gnatcheck` with `ada/gnatcheck.rules`.
- `gnatprove --level=2 --mode=silver` on SPARK units, with checks and warnings
  treated as errors.
- AUnit tests built by `ada/tests/ricemath_roots_tests.gpr` and run from `ada/`.
  They replay `tests/fixtures/problems.tsv` and `tests/fixtures/problems_f32.tsv`
  against the independent oracle and SciPy reference routes and bracket
  properties. They also check API errors, contracts, and this document's example.

The gate places build outputs under `target/ada` using
`-XRICEMATH_ROOTS_BUILD_ROOT=<absolute path to target/ada>`.
Lint exceptions, when justified, use
`pragma Warnings (Off, "<text>", Reason => "<why>")` or
`pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<why>")` paired with
`pragma Annotate (GNATcheck, Exempt_Off, "<rule>")`.

## Example

The complete program instantiates bisection, Brent, Newton with its derivative,
and bracket expansion. These two parts between `--  docs:start` and
`--  docs:end` are checked against the source by `Docs_Hold_The_Example`.
They use the declarations and `Show` procedure in the complete program.

```ada
declare
   Result : constant R.Root_Outcome := Brent (0.0, 2.0);
begin
   Show ("brent", Result);
end;
```

```ada
declare
   Result : constant R.Root_Outcome := Reject (-1.0, 1.0);
begin
   Put_Line ("error " & Status_Kind'Image (Result.Status));
   if Result.Status = No_Sign_Change then
      Put_Line (Images.Image (Result.Error));
   end if;
end;
```

<!-- expected output of ada/examples/example.adb -->
```text
bisect root 1.41421356237
stop TOLERANCE
iterations 40 evaluations 42
brent root 1.41421356237
stop TOLERANCE
iterations 16 evaluations 18
newton root 1.41421356237
stop TOLERANCE
iterations 36 evaluations 38
expanded [-0.25000000000, 1.75000000000] evaluations 6
error NO_SIGN_CHANGE
no sign change in the bracket [-1, 1]: f(lo) = 2, f(hi) = 2
callback calls 104
```
