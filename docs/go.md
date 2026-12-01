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

## Use

- Module path: `github.com/ricemath/ricemath-roots-rust/go`. Package name: `roots`.
- Go 1.24 or newer. The standard library only: no `require` line, no `go.sum`.
- The module is not published. Use it from a clone with a `replace` line in your `go.mod`:

```text
require github.com/ricemath/ricemath-roots-rust/go v0.0.0
replace github.com/ricemath/ricemath-roots-rust/go => ../ricemath-roots-rust/go
```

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

## cgo package

The optional package `rootscgo` has import path
`github.com/ricemath/ricemath-roots-rust/go/cgo`. Build the static library first,
from the repository root:

```sh
cargo build --release -p ricemath-roots-capi
```

With cgo enabled and a C compiler available, import the package and use
`rootscgo.Brent(f, a, b, roots.DefaultOptions[float64]())`. The nine functions
use the types of package `roots`; their `F32` variants take `float32`.
Errors preserve the C detail fields and Rust reason text. A callback panic
reaches the caller after the C call returns. With `CGO_ENABLED=0`, only the
package documentation is built, so the pure Go package remains available for
all cross targets.

Every function evaluation crosses from C to Go. One run of
`cd go && go test -run '^$' -bench . -benchtime 100ms ./cgo/`, on an
Intel Xeon E5-2650 v4 @ 2.20GHz, measured:

| Benchmark | ns/op |
|---|---:|
| BrentGo | 4460 |
| BrentCgo | 12314 |
| BisectGo | 2543 |
| BisectCgo | 26672 |

These are measurements of the cubic `x*x*x - 2*x - 5` on `[2, 3]`, not general
performance guarantees. Choose pure Go by default: it needs no native build and
avoids callback crossings. Choose `rootscgo` when you need to call the Rust
implementation through its C library. The fixture agreement tests use the same
Go problem closures in both packages and log the count of equal root bits.
