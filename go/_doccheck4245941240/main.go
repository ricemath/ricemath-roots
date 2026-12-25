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