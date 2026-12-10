# roots

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/roots.svg)](https://pkg.go.dev/ricemath.com/roots)

`roots` finds a root of a function of one real variable, for `float32` and `float64`.
It is a port in pure Go of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/roots@latest
```

Use Go 1.24 or later (the `go` line of go.mod).
The module needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	"ricemath.com/roots"
)

func main() {
	f := func(x float64) float64 { return x*x - 2 }
	r, err := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("root %.10g\n", r.Root)
	fmt.Printf("stop %v\n", r.Stop)
	fmt.Printf("counted %t\n", r.Iterations > 0 && r.Evaluations > 0)
}
```

```text
root 1.414213562
stop Tolerance
counted true
```

## Functions

| Name | Use |
|---|---|
| `Bisect` | Bisection of a bracket with a sign change. |
| `Brent` | Brent's method, the `brentq` form. |
| `TOMS748` | TOMS Algorithm 748. |
| `Chandrupatla` | Chandrupatla's method. |
| `ITP` | Interpolate, truncate, project. |
| `Ridders` | Ridders' method. |
| `Newton` | Newton's method with a bracket. |
| `Halley` | Halley's method with a bracket. |
| `ExpandBracket` | Expands a bracket about its centre. |
| `DefaultOptions` | Gives `Xtol = 2e-12`, `Rtol = 4 * epsilon` and `MaxIter = 100`. |
| `Options` | Holds `Xtol`, `Rtol` and `MaxIter`. |
| `Root` | The result of a solver. |
| `Bracket` | The ends of a bracket. |
| `Stop` | Why a solver stopped. |
| `Float` | The type set of `float32` and `float64`. |

## Errors

The sentinels are `ErrNoSignChange`, `ErrNonFiniteValue`, `ErrInvalidInput` and `ErrIterationLimit`.
Use `errors.Is` with a sentinel to test the kind.
Use `errors.As` with `*NoSignChangeError`, `*NonFiniteValueError`, `*InvalidInputError` or `*IterationLimitError` to read the data.
The texts of `Error()` are those of the Rust `Display`.

## Accuracy

The solvers take the steps of the Rust code, so the results agree in the bits.
The tests replay the fixtures of the repository for `float64` and `float32`.
The function of the user is the user's own. Go's `math.Exp` may differ in the last bit from a Rust program.

## Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/roots
- https://github.com/ricemath/ricemath-roots/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
