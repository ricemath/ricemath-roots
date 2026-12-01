package roots

import "math"

// Newton finds a root with bracket-safeguarded Newton steps. One call of f is
// one evaluation. Invalid derivatives or steps cause bisection; x0 must be finite
// and inside the closed bracket. Errors match Bisect.
func Newton[T Float](f func(T) (T, T), a, b, x0 T, opts Options[T]) (Root[T], error) {
	return derivativeSolve(func(x T) (T, T, T) { v, d := f(x); return v, d, 0 }, a, b, x0, opts)
}

// Halley finds a root with bracket-safeguarded Halley steps. One call of f is
// one evaluation. Invalid derivatives or corrections cause bisection; x0 must
// be finite and inside the closed bracket. Errors match Bisect.
func Halley[T Float](f func(T) (T, T, T), a, b, x0 T, opts Options[T]) (Root[T], error) {
	return derivativeSolve(f, a, b, x0, opts)
}

func derivativeSolve[T Float](f func(T) (T, T, T), a, b, x0 T, opts Options[T]) (Root[T], error) {
	if !isFinite(x0) || x0 < a || x0 > b {
		if !isFinite(x0) || a <= b || x0 < b || x0 > a {
			return Root[T]{}, &InvalidInputError{Reason: "x0 must be finite and inside the bracket"}
		}
	}
	value := func(x T) T { v, _, _ := f(x); return v }
	var evaluations, iterations uint32
	s, err := start(value, a, b, opts, &evaluations)
	if err != nil {
		return Root[T]{}, err
	}
	if s.done != nil {
		return *s.done, nil
	}
	lo, hi, flo, fhi := s.Lo, s.Hi, s.FLo, s.FHi
	candidate := x0
	halfwidth := func(lo, hi T) T { return T(hi*0.5) - T(lo*0.5) }
	previous := halfwidth(lo, hi)
	twoAgo := previous
	for {
		best, fb := lo, flo
		if fabs(flo) > fabs(fhi) {
			best, fb = hi, fhi
		}
		r := Root[T]{Root: best, Value: fb, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations}
		if opts.Converged(lo, hi, best) {
			r.Stop = StopTolerance
			return r, nil
		}
		m := midpoint(lo, hi)
		if !(lo < m && m < hi) {
			r.Stop = StopNoProgress
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{Best: best, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
		}
		width := halfwidth(lo, hi)
		if !isFinite(candidate) || (iterations > 0 && !(lo < candidate && candidate < hi)) || (iterations >= 2 && width > twoAgo*0.5) {
			candidate = m
		}
		var d1, d2 T
		iterations++
		fx, e := eval(func(x T) T { var v T; v, d1, d2 = f(x); return v }, candidate, &evaluations)
		if e != nil {
			return Root[T]{}, e
		}
		if fx == 0 {
			return Root[T]{Root: candidate, Value: fx, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations, Stop: StopExactZero}, nil
		}
		if oppositeSigns(flo, fx) {
			hi, fhi = candidate, fx
		} else {
			lo, flo = candidate, fx
		}
		step := fx / d1
		correction := 1 - T(T(step*0.5)*(d2/d1))
		if d1 == 0 || !isFinite(d1) || !isFinite(d2) {
			candidate = T(math.NaN())
		} else {
			candidate -= step / correction
		}
		twoAgo, previous = previous, width
	}
}
