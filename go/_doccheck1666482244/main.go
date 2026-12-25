package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

var _ = errors.Is

func main() {
	f := func(x float64) (float64, float64, float64) { return x*x - 2, 2 * x, 2 }
	r, err := roots.Halley(f, 0, 2, 1, roots.DefaultOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
}
