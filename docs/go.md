# Go package roots

The `go/` directory holds `roots`, a pure Go port of every solver of the Rust crate, for
`float32` and `float64`.

## Status

| Part | Content | State |
|---|---|---|
| 1 | Module, `Float`, `Options`, `DefaultOptions`, errors | done |
| 2 | `Bisect` | done |
| 3 | `Brent` and the `libm` ports | done |
| 4 | `TOMS748` | done |
| 5 | `Chandrupatla` and `ITP` | done |
| 6 | `Ridders` | done |
| 7 | `Newton`, `Halley` and `ExpandBracket` | done |
| 8 | This document, the checked example and the README line | done |
| 9 | cgo package | done |
| 10 | `SolveSystem` and `SolveSystemWithJacobian` | done |

## Use

- Module path: `ricemath.com/roots`. Package name: `roots`.
- Go 1.24 or newer. The standard library only: no `require` line, no `go.sum`.
- Install from the module proxy:

```sh
go get ricemath.com/roots@latest
```

- More text is in [go/README.md](../go/README.md).

## API

| Rust | Go |
|---|---|
| `bisect` | `Bisect` |
| `brent` | `Brent` |
| `toms748` | `TOMS748` |
| `chandrupatla` | `Chandrupatla` |
| `itp` | `ITP` |
| `ridders` | `Ridders` |
| `newton` | `Newton` |
| `halley` | `Halley` |
| `expand_bracket` | `ExpandBracket` |
| `system::solve_system`, `system::solve_system_with_jacobian` | `SolveSystem`, `SolveSystemWithJacobian` |
| `SystemOptions`, `SystemRoot`, `SystemStop` | `SystemOptions[T]`, `SystemRoot[T]`, `SystemStop` |
| `polynomial::quadratic_roots`, `polynomial::cubic_roots` | `QuadraticRoots`, `CubicRoots` |
| `polynomial::polynomial_roots`, `polynomial::polynomial_root_errors`, `polynomial::polynomial_roots_work_len` | `PolynomialRoots`, `PolynomialRootErrors`, `PolynomialRootsWorkLen` |
| `Complex`, `SmallRoots` | `Complex[T]` (`Re`, `Im`), `SmallRoots[T]` (slices `Re`, `Im`) |
| `Options`, `Options::default()` | `Options[T]`, `DefaultOptions[T]()` |
| `Root` | `Root[T]` |
| `Bracket` | `Bracket[T]` |
| `Stop` | `Stop` (`StopExactZero`, `StopTolerance`, `StopNoProgress`) |
| `Error::NoSignChange` | `NoSignChangeError[T]`, `ErrNoSignChange` |
| `Error::NonFiniteValue` | `NonFiniteValueError[T]`, `ErrNonFiniteValue` |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` |
| `Error::IterationLimit` | `IterationLimitError[T]`, `ErrIterationLimit` |

`Options` has the fields `Xtol`, `Rtol` and `MaxIter`. `DefaultOptions` gives
`Xtol = 2e-12`, `Rtol = 4 * epsilon` of the type and `MaxIter = 100`.
The type set `Float` holds `float32` and `float64`; the solvers are generic over it.

## Errors

The four sentinels are `ErrNoSignChange`, `ErrNonFiniteValue`, `ErrInvalidInput` and
`ErrIterationLimit`. The four error types are `*NoSignChangeError[T]`,
`*NonFiniteValueError[T]`, `*InvalidInputError` and `*IterationLimitError[T]`.
Use `errors.Is` with a sentinel to test the kind. Use `errors.As` with a pointer to an
error type to read the data. The texts of `Error()` are those of the Rust `Display`.

## Results and bits

The solvers take the steps of the Rust code, so the results agree in the bits.

- `sqrt`, `ceil`, `floor` and `copysign` are exact or correctly rounded in Go, as in libm.
- `log2` and `log2f` are ported from libm 0.2.16 in `go/libm.go`, because `math.Log2`
  differs.
- A product that feeds a sum is written `T(x*y) + z`. The conversion stops every
  architecture from fusing the product into an FMA.
- The function of the user is the user's own. Go's `math.Exp` may differ in the last bit
  from a Rust program.

## Tests

The Go tests replay `tests/fixtures/problems.tsv` and `tests/fixtures/problems_f32.tsv`
with the routes of `tests/common/replay.rs`. The Go steps of `tools/gate.sh` run:

- `gofumpt -l go` and `goimports -l go`: both print nothing;
- `go vet ./...`;
- `staticcheck ./...`;
- `golangci-lint run ./...` with `go/.golangci.yml`;
- `go test -race ./...`;
- cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian
  linux/s390x.

## Example

The two parts of `go/example_test.go` between the lines `// docs:start` and
`// docs:end` are below. `go test` keeps them equal to this document.

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g\n", r.Root)
fmt.Printf("stop %v\n", r.Stop)
fmt.Printf("counted %t\n", r.Iterations > 0 && r.Evaluations > 0)
```

```go
f := func(x float64) float64 { return x*x - 2 }
_, err := roots.Brent(f, 3, 4, roots.DefaultOptions[float64]())
fmt.Println(errors.Is(err, roots.ErrNoSignChange))
var nsc *roots.NoSignChangeError[float64]
if errors.As(err, &nsc) {
	fmt.Printf("f(%g) = %g, f(%g) = %g\n", nsc.Lo, nsc.FLo, nsc.Hi, nsc.FHi)
}
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->
```text
root 1.414213562
stop Tolerance
counted true
true
f(3) = 7, f(4) = 14
no sign change in the bracket [3, 4]: f(lo) = 7, f(hi) = 14
```

## Systems of equations

`SolveSystem` and `SolveSystemWithJacobian` find the root of n equations in n unknowns, with n from 1 to 50.
They are ports of `ricemath_roots::system`. `MaxUnknowns` is 50. `WorkLen(n)` gives `2 n^2 + 11 n`; the Go code allocates
its own work memory, so you do not need it. `SystemOptions[T]` has `FTol`, `XTol`, `MaxEvals`, `Scale` and `Step`;
`DefaultSystemOptions[T]()` gives the defaults of the Rust crate. The result is a `SystemRoot[T]` with `X`, `F`, `Stop`,
`Residual`, `Iterations`, `Evaluations`, `JacobianEvaluations` and `Condition`. `Stop` is `SystemResidual`, `SystemStep`,
`SystemNoProgress` or `SystemEvaluationLimit`. Your function `f(x, out []T) bool` fills `out` and returns `false` for a
point that is not allowed. The errors are `ErrInvalidInput` and `ErrNonFiniteValue`, as for the other solvers. The package is pure Go, so a
callback never crosses a C call. A panic in your callback is yours: the package does not catch it.

The example is the marked part of `go/system_test.go`. `go test` keeps it equal to this document.

```go
// x^2 + y^2 = 4 and x y = 1, from (2, 0.5).
f := func(x, out []float64) bool {
	out[0] = x[0]*x[0] + x[1]*x[1] - 4
	out[1] = x[0]*x[1] - 1
	return true
}
x := []float64{2, 0.5}
r, err := roots.SolveSystem(f, x, roots.DefaultSystemOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("x %.8f y %.8f\n", r.X[0], r.X[1])
fmt.Printf("stop %v\n", r.Stop)
```

```text
x 1.93185165 y 0.51763809
stop Residual
```

## All roots of a polynomial

These functions are ports of `ricemath_roots::polynomial`. They find the real and complex roots of a polynomial with real coefficients.
The plain call comes first: `QuadraticRoots(a, b, c)` and `CubicRoots(a, b, c, d)` take the usual names, `a` is the leading coefficient. They return a
`SmallRoots[T]` with the slices `Re` and `Im`. `PolynomialRoots(coefficients, roots, work, opts)` takes the coefficients with the constant term first
(ascending powers), at least 2 values, all finite, the last one not 0. `roots` is a slice of `Complex[T]` with `len(coefficients)-1` elements. `work` has at least
`PolynomialRootsWorkLen(degree)` values (`3 * (degree + 1)`). It returns the number of sweeps. Only `opts.MaxIter` is read.
`PolynomialRootErrors(coefficients, roots, errors)` fills `errors` with a bound of the distance of each root to the nearest true root.
The unit of a root is the unit of `x`. The errors are `ErrInvalidInput` (a wrong length, a value that is not finite, `a = 0`) and
`ErrIterationLimit` (a root did not stop within `MaxIter` sweeps). The package is pure Go, so a callback never crosses a C call (these functions take no callback).

The example is the marked part of `go/polynomial_test.go`. `go test` keeps it equal to this document.

```go
// x^2 - 3x + 2 = 0, then x^2 + 2x + 5 = 0 (constant term first).
q, err := roots.QuadraticRoots(1.0, -3.0, 2.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.1f %.1f\n", q.Re[0], q.Re[1])
c := []float64{5, 2, 1}
z := make([]roots.Complex[float64], len(c)-1)
work := make([]float64, roots.PolynomialRootsWorkLen(len(c)-1))
if _, err := roots.PolynomialRoots(c, z, work, roots.DefaultOptions[float64]()); err != nil {
	fmt.Println("error:", err)
	return
}
for _, r := range z {
	fmt.Printf("%.6f %+.6fi\n", r.Re, r.Im)
}
```

```text
1.0 2.0
-1.000000 +2.000000i
-1.000000 -2.000000i
```

## cgo package

Import `ricemath.com/roots/cgo` as `rootscgo`; it needs cgo and a C compiler.
First run `cargo build --release -p ricemath-roots-capi` from the repository root. Functions use `roots` types; `F32` variants use `float32`.
Every evaluation crosses from C to Go: choose pure Go for portability and speed, or cgo to call Rust.
One `cd go && go test -run '^$' -bench . -benchtime 100ms ./cgo/` run on Intel Xeon E5-2650 v4 @ 2.20GHz, for `x*x*x - 2*x - 5` on `[2, 3]`, measured:

| Solver | Go (ns/op) | cgo (ns/op) |
|---|---:|---:|
| Brent | 4460 | 12314 |
| Bisect | 2543 | 26672 |
