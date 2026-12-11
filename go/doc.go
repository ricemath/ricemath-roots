// Package roots finds a root of a function of one real variable, for float32 and float64.
// It is a port of the Rust crate ricemath-roots of this repository.
// The package is pure Go and uses the standard library only.
//
// # Solvers
//
// The bracketed solvers are [Bisect], [Brent], [TOMS748], [Chandrupatla], [ITP] and [Ridders].
// They take a function and a bracket with a sign change.
// [Newton] and [Halley] use derivatives and keep a bracket.
// [ExpandBracket] grows a bracket about its center.
// Give a solver the options from [DefaultOptions] or your own [Options].
// A solver returns a [Root] and its [Stop] reason.
//
// # Types
//
// The type set [Float] holds float32 and float64. The solvers are generic over it.
// [Options] holds Xtol, Rtol and MaxIter. [Bracket] holds the ends of a bracket.
//
// # Errors
//
// A solver returns an error value. It does not panic on bad input.
// The sentinels are [ErrNoSignChange], [ErrNonFiniteValue], [ErrInvalidInput]
// and [ErrIterationLimit]. Use [errors.Is] to test the kind.
// Use [errors.As] with [NoSignChangeError], [NonFiniteValueError], [InvalidInputError]
// or [IterationLimitError] to read the data.
//
// # Examples
//
// See the examples of this package, and the file docs/go.md of the repository.
package roots
