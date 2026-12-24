package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

func main() {
	f := func(x float64) float64 { return x*x - 2 }
	_, err := roots.Brent(f, 3, 4, roots.DefaultOptions[float64]())
	fmt.Println(errors.Is(err, roots.ErrNoSignChange))
	var nsc *roots.NoSignChangeError[float64]
	if errors.As(err, &nsc) {
		fmt.Printf("f(%g) = %g, f(%g) = %g\n", nsc.Lo, nsc.FLo, nsc.Hi, nsc.FHi)
	}
	fmt.Println(err)
}