package roots_test

import (
	"errors"
	"fmt"

	roots "github.com/ricemath/ricemath-roots-rust/go"
)

func ExampleBisect() {
	f := func(x float64) float64 { return x*x - 2 }
	r, err := roots.Bisect(f, 0, 2, roots.DefaultOptions[float64]())
	fmt.Printf("%v %.12g %v %d %d\n", err, r.Root, r.Stop, r.Iterations, r.Evaluations)
	// Output:
}

func ExampleBrent() {
	// docs:start
	f := func(x float64) float64 { return x*x - 2 }
	r, err := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("root %.12g\n", r.Root)
	fmt.Printf("stop %v\n", r.Stop)
	fmt.Printf("iterations %d, evaluations %d\n", r.Iterations, r.Evaluations)
	// docs:end
	// Output:
}

func ExampleNewton() {
	f := func(x float64) (float64, float64) { return x*x - 2, 2 * x }
	r, err := roots.Newton(f, 0, 2, 1, roots.DefaultOptions[float64]())
	fmt.Printf("%v %.12g %v %d %d\n", err, r.Root, r.Stop, r.Iterations, r.Evaluations)
	// Output:
}

func ExampleExpandBracket() {
	f := func(x float64) float64 { return x*x - 2 }
	b, err := roots.ExpandBracket(f, 2, 3, 2, 10)
	fmt.Printf("%v [%g, %g] %d\n", err, b.Lo, b.Hi, b.Evaluations)
	// Output:
}

func Example_errors() {
	// docs:start
	f := func(x float64) float64 { return x*x - 2 }
	_, err := roots.Brent(f, 3, 4, roots.DefaultOptions[float64]())
	fmt.Println(errors.Is(err, roots.ErrNoSignChange))
	var nsc *roots.NoSignChangeError[float64]
	if errors.As(err, &nsc) {
		fmt.Printf("f(%g) = %g, f(%g) = %g\n", nsc.Lo, nsc.FLo, nsc.Hi, nsc.FHi)
	}
	fmt.Println(err)
	// docs:end
	// Output:
}
