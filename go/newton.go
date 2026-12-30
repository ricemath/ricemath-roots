package roots

import "math"

// Newton uses safeguarded Newton steps, counting each call once; x0 must be inside [a,b].
func Newton[T Float](f func(T) (T, T), a, b, x0 T, opts Options[T]) (Root[T], error) {
	return derivativeSolve(func(x T) (T, T, T) { v, d := f(x); return v, d, 0 }, a, b, x0, opts)
}

// Halley uses safeguarded Halley steps, counting each call once; x0 must be inside [a,b].
func Halley[T Float](f func(T) (T, T, T), a, b, x0 T, opts Options[T]) (Root[T], error) {
	return derivativeSolve(f, a, b, x0, opts)
}

func derivativeSolve[T Float](f func(T) (T, T, T), a, b, x0 T, opts Options[T]) (Root[T], error) {
	var evaluations, iterations uint32
	s, err := derivativeStart(f, a, b, x0, opts, &evaluations)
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
		if !derivativeInside(m, lo, hi) {
			r.Stop = StopNoProgress
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{Best: best, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
		}
		width := halfwidth(lo, hi)
		if !isFinite(candidate) || (iterations > 0 && !derivativeInside(candidate, lo, hi)) || (iterations >= 2 && width > twoAgo*0.5) {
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
		candidate = derivativeNext(candidate, fx, d1, d2)
		twoAgo, previous = previous, width
	}
}

func derivativeInside[T Float](x, lo, hi T) bool { return lo < x && x < hi }
func derivativeNext[T Float](x, fx, d1, d2 T) T {
	if d1 == 0 || !isFinite(d1) || !isFinite(d2) {
		return T(math.NaN())
	}
	step := fx / d1
	adj := step * d2 / d1 / 2
	// The Halley correction is valid only when |adj| < 1; else take the Newton step.
	if adj < 1 && adj > -1 {
		return x - step/(1-adj)
	}
	return x - step
}

func derivativeStart[T Float](f func(T) (T, T, T), a, b, x0 T, opts Options[T], evaluations *uint32) (startState[T], error) {
	if !isFinite(x0) || x0 < min(a, b) || x0 > max(a, b) {
		return startState[T]{}, &InvalidInputError{Reason: "x0 must be finite and inside the bracket"}
	}
	return start(func(x T) T { v, _, _ := f(x); return v }, a, b, opts, evaluations)
}
