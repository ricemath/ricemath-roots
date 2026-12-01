// Package roots does one-dimensional root finding for float32 and float64. It is a port in
// pure Go, with the standard library only, of the Rust crate ricemath-roots of this repository.
package roots

import (
	"math"
	"strconv"
)

// Version is the version of the package, the same as the version of the Rust crate.
const Version = "0.1.0"

// Float is the set of types that the solvers accept.
type Float interface{ ~float32 | ~float64 }

// Options holds the tolerances and the iteration limit of a solver. A bracketing solver
// stops when its bracket [a, b] and its estimate x satisfy |b - a| <= Xtol + Rtol * |x|.
type Options[T Float] struct {
	// Xtol is the absolute tolerance on the width of the bracket. Finite and at least 0.
	Xtol T

	// Rtol is the relative tolerance on the width of the bracket. Finite and at least 0.
	Rtol T

	// MaxIter is the largest number of iterations. At least 1.
	MaxIter uint32
}

// DefaultOptions gives Xtol = 2e-12, Rtol = 4 * epsilon of T and MaxIter = 100.
func DefaultOptions[T Float]() Options[T] {
	xtol := 2e-12
	epsilon := 0x1p-52
	if bitSize[T]() == 32 {
		epsilon = 0x1p-23
	}
	return Options[T]{Xtol: T(xtol), Rtol: 4 * T(epsilon), MaxIter: 100}
}

// Tolerance is the tolerance on the bracket width at the estimate x: Xtol + Rtol * |x|.
func (o Options[T]) Tolerance(x T) T {
	return o.Xtol + T(o.Rtol*abs(x))
}

// Converged reports whether the bracket [a, b] (either order) meets the tolerance at x.
func (o Options[T]) Converged(a, b, x T) bool {
	return abs(b-a) <= o.Tolerance(x)
}

// Validate checks the fields. The error is an *InvalidInputError that names the first field
// that is wrong.
func (o Options[T]) Validate() error {
	ok := func(v T) bool { return v >= 0 && !math.IsInf(float64(v), 1) }
	switch {
	case !ok(o.Xtol):
		return &InvalidInputError{Reason: "xtol must be finite and at least 0"}
	case !ok(o.Rtol):
		return &InvalidInputError{Reason: "rtol must be finite and at least 0"}
	case o.MaxIter == 0:
		return &InvalidInputError{Reason: "max_iter must be at least 1"}
	}
	return nil
}

// abs is the absolute value. The conversions to float64 and back are exact.
func abs[T Float](v T) T {
	return T(math.Abs(float64(v)))
}

// bitSize is 32 or 64: 1 + 2^-30 rounds to 1 only in the 32-bit format.
func bitSize[T Float]() int {
	one, tiny := T(1), T(0x1p-30)
	if T(one+tiny) == one {
		return 32
	}
	return 64
}

// Stop says why a successful run ended. The values are those of the C library.
type Stop int

const (
	// StopExactZero means that the function value at the root is exactly 0.
	StopExactZero Stop = iota + 1
	// StopTolerance means that the bracket meets the tolerance rule of Options.
	StopTolerance
	// StopNoProgress means that the bracket ends are neighbouring floats.
	StopNoProgress
)

// String gives the name of the Rust variant.
func (s Stop) String() string {
	switch s {
	case StopExactZero:
		return "ExactZero"
	case StopTolerance:
		return "Tolerance"
	case StopNoProgress:
		return "NoProgress"
	}
	return "Stop(" + strconv.Itoa(int(s)) + ")"
}

// Root is a root found by a solver.
type Root[T Float] struct {
	// Root is the root estimate. It is inside Bracket (ends included).
	Root T

	// Value is the function value at Root, as the solver computed it.
	Value T

	// Bracket is the final bracket {lo, hi}, lo <= hi. The function has a sign change (or a
	// zero) between its ends, except that for StopExactZero the bracket may be wider.
	Bracket [2]T

	// Iterations is the number of iterations.
	Iterations uint32

	// Evaluations is the number of function evaluations.
	Evaluations uint32

	// Stop says why the run ended.
	Stop Stop
}

// Bracket is an interval with a sign change, found by an expansion.
type Bracket[T Float] struct {
	// Lo and Hi are the lower and the upper end.
	Lo, Hi T

	// FLo and FHi are the function values at Lo and Hi.
	FLo, FHi T

	// Evaluations is the number of function evaluations.
	Evaluations uint32
}
