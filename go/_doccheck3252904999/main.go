package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

var _ = errors.Is

func main() {
	o := roots.DefaultOptions[float64]()
	fmt.Println(o.Xtol, o.Rtol, o.MaxIter)
	s := roots.DefaultOptions[float32]()
	fmt.Println(s.Xtol, s.Rtol, s.MaxIter)
}
