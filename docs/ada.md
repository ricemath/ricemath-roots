# Ada library ricemath_roots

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
| 9 | Document, checked example and README entry | done |
| 10 | Thin C binding | done |

## Use

Use GNAT with Ada 2022 support and `gprbuild`; the library has no external Ada dependency. Only tests need AUnit.

- Alire: the crate is not in the index. From a clone, use `alr with ricemath_roots --use=<path to ada/>`.
- GPR: put `ada/` on `GPR_PROJECT_PATH` and add `with "ricemath_roots.gpr";` to your project.
- Example: from the repository root, run `gprbuild -P ada/examples/examples.gpr -p -j2`, then `ada/build/examples/example`.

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
| `Root`, `Bracket` | `Root_Info`, `Bracket_Info` |
| `Result<Root, Error>`, `Result<Bracket, Error>` | `Root_Outcome`, `Bracket_Outcome` |
| `Stop` | `Stop_Reason` |
| `Stop::ExactZero`, `Stop::Tolerance`, `Stop::NoProgress` | `Exact_Zero`, `Tolerance`, `No_Progress` |
| `Error` | `Error_Info`, discriminated by `Error_Status` |
| `Error::NoSignChange` | `No_Sign_Change` |
| `Error::NonFiniteValue` | `Non_Finite_Value` |
| `Error::InvalidInput` | `Invalid_Input` with an `Invalid_Reason` |
| `Error::IterationLimit` | `Iteration_Limit` |

`Ricemath_Roots.Generic_Roots` is generic over `type Real is digits <>`. The supplied instances `Ricemath_Roots.Long_Float_Roots` and `Ricemath_Roots.Float_Roots` (`Long_Float_Roots` and `Float_Roots` below) use predefined `Long_Float` and `Float`. On GNAT IEEE targets these correspond to Rust `f64` and `f32`.

Each solver is generic over a callback. For local state, declare a nested function and instantiate the solver in its enclosing scope. In the [complete example](../ada/examples/example.adb), `F` increments local `Calls`; `function Brent is new R.Brent (F);` binds it without an access value or global callback state.

The six bracketing solvers take `(A, B, O)`, with `O` defaulting to `Default_Options`. Newton takes `(A, B, X0, O)` and a procedure `F (X : Real; Value, D1 : out Real)`; Halley adds `D2 : out Real`. One callback call is one evaluation. `Expand_Bracket` takes `(A, B, Factor, Max_Steps)`. Ends may be reversed; supply a continuous function with a sign change or endpoint zero. Interior poles remain the caller's concern.

`Options` contains `Xtol`, `Rtol`, `Max_Iter`, defaulting to `2e-12`, `4 * Real'Model_Epsilon`, `100`. Tolerances must be finite and nonnegative, and `Max_Iter` positive. Convergence uses `abs (Hi - Lo) <= Xtol + Rtol * abs (Root)`. `Root_Info` holds `Root`, `Value`, `Lo`, `Hi`, `Iterations`, `Evaluations`, `Stop`; `Bracket_Info` holds `Lo`, `Hi`, `F_Lo`, `F_Hi`, `Evaluations`. Counts use `Interfaces.Unsigned_32`.

## Errors

`Root_Outcome` and `Bracket_Outcome` have a `Status_Kind` discriminant `Status`. Check `Status = Ok` before selecting `Root` or `Bracket`; otherwise select `Error`. Selecting the wrong variant raises `Constraint_Error`. `Error_Info` holds `Lo`, `Hi`, `F_Lo`, `F_Hi` for `No_Sign_Change`; `X`, `Value` for `Non_Finite_Value`; `Reason` for `Invalid_Input`; or `Best`, `Last_Lo`, `Last_Hi`, `Iterations`, `Evaluations` for `Iteration_Limit`. `Ricemath_Roots.Text` gives reason text.

With a context clause for `Ricemath_Roots.Generic_Roots.Images`, instantiate child `R.Images` and call `Images.Image (Result.Error)`: `Image` gives the Rust error text. Failures return records; callback exceptions propagate. Newton and Halley reject nonfinite or out-of-bracket starts; nonfinite function values return errors, while unusable derivatives trigger bisection. Expansion requires a finite factor greater than one and rejects overflowing ends.

## Contracts and SPARK

The `Post` of each of `Bisect`, `Brent`, `Ridders`, `Chandrupatla`, `ITP`, `TOMS748`, `Newton` and `Halley` states that success has `Lo <= Root <= Hi` and `Iterations <= O.Max_Iter`. The `Post` of `Expand_Bracket` requires an endpoint zero or opposite signs and at most `2 + 2 * Max_Steps` evaluations, using wide arithmetic. `-gnata` enables assertions.

There are no `Pre` aspects: operations check input ranges internally so invalid tolerances, bracket ends, factors and starts retain their error results. `Error_Status` excludes `Ok`; discriminants protect variant access.

`Ricemath_Roots`, the enumeration and reason-text unit, is `SPARK_Mode => On`; the gate proves it with `gnatprove --level=2 --mode=silver`. `Generic_Roots` and its solver subunits, `Generic_Roots.Float_Ops`, `Generic_Roots.Images`, `Libm_Log2` and the supplied instances are `SPARK_Mode => Off`: SPARK models floats without NaN and infinities, which the API handles as Rust does. Tests and the example are Off for I/O, stateful callbacks and AUnit access values. Runtime contracts and fixture replay check the solvers.

`-gnatVa` enables validity checks; `-gnatVF` excludes float validity checks so NaN and infinities reach explicit API checks and return error records.

## Results and bits

`Sqrt`, `Ceiling`, `Floor` and `Copy_Sign` are exact or correctly rounded on supported GNAT IEEE targets, matching Rust's libm. `Log2` and `Log2f` in `Ricemath_Roots.Libm_Log2` are ported from libm 0.2.16. `-ffp-contract=off` prevents fused products and sums, preserving separate rounding.

The user's function is the user's: its math library and evaluation order can change the last bits. Bit agreement requires matching representations and callback results; tests check both supplied instances.

## Lint and tests

The Ada steps of `tools/gate.sh` run `gprbuild -P ada/ricemath_roots.gpr -p -j2` with `-gnat2022`, `-gnatwa`, `-gnatwe`, `-gnatVa`, `-gnatVF`, `-gnata`, `-gnaty3abcefhiklmnoOprsStux`, `-ffp-contract=off`, `-O1`; `gnatformat --check`; `gnatcheck` with `ada/gnatcheck.rules`; and `gnatprove --level=2 --mode=silver` with checks and warnings treated as errors.

AUnit tests build with `ada/tests/ricemath_roots_tests.gpr` and run from `ada/`. They replay `tests/fixtures/problems.tsv` and `tests/fixtures/problems_f32.tsv` against independent oracle and SciPy routes and bracket properties, and check errors, contracts and this example. The gate uses `-XRICEMATH_ROOTS_BUILD_ROOT=<absolute path to target/ada>` for outputs under `target/ada`.

Justified lint exceptions use `pragma Warnings (Off, "<text>", Reason => "<why>")` or `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<why>")` paired with `pragma Annotate (GNATcheck, Exempt_Off, "<rule>")`.

## Example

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

## Thin C binding

`ada/binding/ricemath_roots_c.gpr` supplies the optional C binding. Build the
Rust static library first from the repository root:

```sh
cargo build --release -p ricemath-roots-capi
```

Add `with "ricemath_roots_c.gpr";` to your project and put `ada/binding/` on
`GPR_PROJECT_PATH`. The project links `target/release/libricemath_roots_capi.a`
by default; set `RICEMATH_ROOTS_CAPI_LIB` to an absolute library path to override
it. It also links `dl`, `pthread` and `m` on Linux.

`Ricemath_Roots_C` mirrors every C header declaration. For the native Ada call
shape, instantiate a solver in `Ricemath_Roots_C.Solvers.Long_Float_Roots` or
`Ricemath_Roots_C.Solvers.Float_Roots`, using the options and outcomes from the
corresponding native Ada package. Errors retain the C detail fields; callback
exceptions are saved inside the trampoline and reraised after C returns.

Choose the binding to use the Rust implementation and obtain the Rust bits
for the same callback values. Every function evaluation crosses from C to Ada.
Choose the native Ada port for an Ada-only build and direct Ada callbacks.
The binding requires the Rust C library and its standard-library runtime.

The AUnit agreement test in `ada/binding/tests/binding_tests.adb` compares both
precisions against the native port on the generated fixtures, including all
nine operations (derivative solvers use rows with derivatives). It checks the
route O agreement bound and equal stop reasons, detailed error fields, nested
callback contexts, and saved callback exceptions. Build it with
`gprbuild -P ada/binding/tests/binding_tests.gpr -p -j2` and run the resulting
`binding_tests` executable from `ada/`. It reports equal root-bit counts for
each fixture file; the current counts are 1,742 for f64 and 1,645 for f32.
