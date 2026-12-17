package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

var _ = errors.Is

func main() {
	o := roots.DefaultOptions[float64]()
	fmt.Println(o.Converged(1.4, 1.5, 1.45))
}
