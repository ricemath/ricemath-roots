package roots_test

import (
	"errors"
	"fmt"

	roots "ricemath.com/roots"
)

func ExampleBisect() {
	f := func(x float64) float64 { return x*x - 2 }
	r, err := roots.Bisect(f, 0, 2, roots.DefaultOptions[float64]())
	fmt.Printf("%v %.10g %v %t\n", err, r.Root, r.Stop, r.Evaluations > 0)
	// Output: <nil> 1.414213562 Tolerance true
}

func ExampleBrent() {
	// docs:start
	f := func(x float64) float64 { return x*x - 2 }
	r, err := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("root %.10g\n", r.Root)
	fmt.Printf("stop %v\n", r.Stop)
	fmt.Printf("counted %t\n", r.Iterations > 0 && r.Evaluations > 0)
	// docs:end
	// Output:
	// root 1.414213562
	// stop Tolerance
	// counted true
}

func ExampleNewton() {
	f := func(x float64) (float64, float64) { return x*x - 2, 2 * x }
	r, err := roots.Newton(f, 0, 2, 1, roots.DefaultOptions[float64]())
	fmt.Printf("%v %.10g %v %t\n", err, r.Root, r.Stop, r.Evaluations > 0)
	// Output: <nil> 1.414213562 Tolerance true
}

func ExampleExpandBracket() {
	f := func(x float64) float64 { return x*x - 2 }
	b, err := roots.ExpandBracket(f, 2, 3, 2, 10)
	fmt.Printf("%v [%g, %g] %t\n", err, b.Lo, b.Hi, b.Evaluations > 0)
	// Output: <nil> [0.5, 4.5] true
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
	// true
	// f(3) = 7, f(4) = 14
	// no sign change in the bracket [3, 4]: f(lo) = 7, f(hi) = 14
}

func ExampleCountRealRoots() {
	n, err := roots.CountRealRoots([]int64{1, -3, 0, 1}) // x^3 - 3x + 1, constant term first
	fmt.Println(n, err)
	// Output: 3 <nil>
}
