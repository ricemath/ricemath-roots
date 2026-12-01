package roots

import (
	"errors"
	"fmt"
	"math"
	"strconv"
)

// The sentinels of the error types, for errors.Is. The types are named after the variants of
// the Rust Error.
var (
	ErrNoSignChange   = errors.New("no sign change in the bracket")
	ErrNonFiniteValue = errors.New("the function returned a value that is not finite")
	ErrInvalidInput   = errors.New("invalid input")
	ErrIterationLimit = errors.New("iteration limit reached")
)

// NoSignChangeError says that the function has the same sign at both ends of the bracket, and
// neither value is 0.
type NoSignChangeError[T Float] struct {
	Lo, Hi, FLo, FHi T
}

// Error gives the same text as the Rust Display.
func (e *NoSignChangeError[T]) Error() string {
	return fmt.Sprintf("no sign change in the bracket [%s, %s]: f(lo) = %s, f(hi) = %s",
		num(e.Lo), num(e.Hi), num(e.FLo), num(e.FHi))
}

// Is reports whether target is ErrNoSignChange.
func (e *NoSignChangeError[T]) Is(target error) bool { return target == ErrNoSignChange }

// NonFiniteValueError says that the function returned NaN or an infinite value at X.
type NonFiniteValueError[T Float] struct {
	X, Value T
}

// Error gives the same text as the Rust Display.
func (e *NonFiniteValueError[T]) Error() string {
	return fmt.Sprintf("the function returned %s at x = %s", num(e.Value), num(e.X))
}

// Is reports whether target is ErrNonFiniteValue.
func (e *NonFiniteValueError[T]) Is(target error) bool { return target == ErrNonFiniteValue }

// InvalidInputError says that an argument or an option is not valid.
type InvalidInputError struct {
	Reason string
}

// Error gives the same text as the Rust Display.
func (e *InvalidInputError) Error() string { return "invalid input: " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// IterationLimitError says that the iteration limit was reached before the tolerance was met.
// Best is the bracket end with the smaller absolute function value.
type IterationLimitError[T Float] struct {
	Best        T
	Bracket     [2]T
	Iterations  uint32
	Evaluations uint32
}

// Error gives the same text as the Rust Display.
func (e *IterationLimitError[T]) Error() string {
	return fmt.Sprintf("iteration limit reached after %d iterations: best estimate %s in [%s, %s]",
		e.Iterations, num(e.Best), num(e.Bracket[0]), num(e.Bracket[1]))
}

// Is reports whether target is ErrIterationLimit.
func (e *IterationLimitError[T]) Is(target error) bool { return target == ErrIterationLimit }

// num writes a number as the Rust Display does: no exponent, the shortest digits.
func num[T Float](v T) string {
	f := float64(v)
	switch {
	case math.IsInf(f, 1):
		return "inf"
	case math.IsInf(f, -1):
		return "-inf"
	}
	return strconv.FormatFloat(f, 'f', -1, bitSize[T]())
}
