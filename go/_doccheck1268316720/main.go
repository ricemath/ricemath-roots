package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

var _ = errors.Is

func main() {
	// x^2 + y^2 = 4 and x y = 1, from (2, 0.5).
	f := func(x, out []float64) bool {
		out[0] = x[0]*x[0] + x[1]*x[1] - 4
		out[1] = x[0]*x[1] - 1
		return true
	}
	jac := func(x, out []float64) bool {
		out[0], out[1], out[2], out[3] = 2*x[0], 2*x[1], x[1], x[0]
		return true
	}
	x := []float64{2, 0.5}
	r, err := roots.SolveSystemWithJacobian(f, jac, x, roots.DefaultSystemOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x %.8f y %.8f\n", r.X[0], r.X[1])
	fmt.Printf("stop %v\n", r.Stop)
}
