package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

var _ = errors.Is

func main() {
	o := roots.DefaultOptions[float64]()
	o.Xtol = -1
	err := o.Validate()
	fmt.Println(err)
	fmt.Println(errors.Is(err, roots.ErrInvalidInput))
}
