# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/roots@latest
```

For a fixed version, use `go get ricemath.com/roots@v0.1.1`.
Import the package:

```go
import "ricemath.com/roots"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/roots"
)

func main() {
	f := func(x float64) float64 { return x*x - 2 }
	r, _ := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
	fmt.Printf("%.10g\n", r.Root)
}
```

The output is `1.414213562`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository. Go reads this from 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-roots
cd ricemath-roots/go
go test ./...
```

The tests that need the repository run only in a clone.

## Maintainers

The folder cgo holds a package that calls the Rust C library.
Its tests need the build tag `ricemath_capi`.
