package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

var _ = errors.Is

func main() {
	f := func(x float64) float64 { return x*x - 2 }
	b, err := roots.ExpandBracket(f, 2, 3, 2, 10)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("[%g, %g] after %d calls\n", b.Lo, b.Hi, b.Evaluations)
}
