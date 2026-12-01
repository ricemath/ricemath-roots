package roots

import (
	"errors"
	"fmt"
	"strconv"
	"strings"
)

// Sentinels of the error types (the Rust Error variants); Error gives the Rust Display text.
var (
	ErrNoSignChange   = errors.New("no sign change in the bracket")
	ErrNonFiniteValue = errors.New("the function returned a value that is not finite")
	ErrInvalidInput   = errors.New("invalid input")
	ErrIterationLimit = errors.New("iteration limit reached")
)

// NoSignChangeError says that the function has the same sign at both ends, and no zero there.
type NoSignChangeError[T Float] struct{ Lo, Hi, FLo, FHi T }

func (e *NoSignChangeError[T]) Error() string {
	return fmt.Sprintf("no sign change in the bracket [%s, %s]: f(lo) = %s, f(hi) = %s",
		num(e.Lo), num(e.Hi), num(e.FLo), num(e.FHi))
}

// Is reports whether target is ErrNoSignChange.
func (e *NoSignChangeError[T]) Is(target error) bool { return target == ErrNoSignChange }

// NonFiniteValueError says that the function returned NaN or an infinite value at X.
type NonFiniteValueError[T Float] struct{ X, Value T }

func (e *NonFiniteValueError[T]) Error() string {
	return fmt.Sprintf("the function returned %s at x = %s", num(e.Value), num(e.X))
}

// Is reports whether target is ErrNonFiniteValue.
func (e *NonFiniteValueError[T]) Is(target error) bool { return target == ErrNonFiniteValue }

// InvalidInputError says that an argument or an option is not valid.
type InvalidInputError struct{ Reason string }

func (e *InvalidInputError) Error() string { return "invalid input: " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// IterationLimitError means out of iterations. Best is the bracket end with the smaller |f|.
type IterationLimitError[T Float] struct {
	Best                    T
	Bracket                 [2]T
	Iterations, Evaluations uint32
}

func (e *IterationLimitError[T]) Error() string {
	return fmt.Sprintf("iteration limit reached after %d iterations: best estimate %s in [%s, %s]",
		e.Iterations, num(e.Best), num(e.Bracket[0]), num(e.Bracket[1]))
}

// Is reports whether target is ErrIterationLimit.
func (e *IterationLimitError[T]) Is(target error) bool { return target == ErrIterationLimit }

// num writes a number as the Rust Display does: no exponent, the shortest digits.
func num[T Float](v T) string {
	s := strconv.FormatFloat(float64(v), 'f', -1, bitSize[T]())
	// Go writes "+Inf" and "-Inf" where Rust writes "inf" and "-inf"; NaN is the same.
	return strings.TrimPrefix(strings.Replace(s, "Inf", "inf", 1), "+")
}
