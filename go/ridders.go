package roots

// Ridders finds a root in a sign-changing bracket by an exponential fit about the midpoint.
// There are two initial evaluations and at most two per iteration.
// It returns *InvalidInputError for invalid options or nonfinite bracket ends,
// *NoSignChangeError[T] for nonzero end values of the same sign,
// *NonFiniteValueError[T] for a nonfinite function value, and
// *IterationLimitError[T] when the iteration budget is exhausted.
// With default options, f(x) = x - 1 on the full range [-Max, Max] returns *IterationLimitError[T].
func Ridders[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error) {
	var evaluations, iterations uint32
	s, err := start(f, a, b, opts, &evaluations)
	if err != nil {
		return Root[T]{}, err
	}
	if s.done != nil {
		return *s.done, nil
	}
	lo, hi, flo, fhi := s.Lo, s.Hi, s.FLo, s.FHi
	for {
		r, mid, done := riddersReady(lo, hi, flo, fhi, iterations, evaluations, opts)
		if done {
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{Best: r.Root, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
		}
		iterations++
		fm, err := eval(f, mid, &evaluations)
		if err != nil {
			return Root[T]{}, err
		}
		if fm == 0 {
			r.Root, r.Value, r.Iterations, r.Evaluations, r.Stop = mid, fm, iterations, evaluations, StopExactZero
			return r, nil
		}
		candidate, denominator := riddersFit(lo, flo, fhi, mid, fm)
		if oppositeSigns(flo, fm) {
			hi, fhi = mid, fm
		} else {
			lo, flo = mid, fm
		}
		if denominator == 0 || lo >= candidate || candidate >= hi {
			continue
		}
		fc, err := eval(f, candidate, &evaluations)
		if err != nil {
			return Root[T]{}, err
		}
		if fc == 0 {
			return Root[T]{Root: candidate, Value: fc, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations, Stop: StopExactZero}, nil
		}
		if oppositeSigns(flo, fc) {
			hi, fhi = candidate, fc
			continue
		}
		lo, flo = candidate, fc
	}
}

// riddersReady returns the better end and the midpoint.
// done is set when the bracket already meets the tolerance or cannot shrink.
func riddersReady[T Float](lo, hi, flo, fhi T, iterations, evaluations uint32, opts Options[T]) (Root[T], T, bool) {
	best, value := lo, flo
	if fabs(flo) > fabs(fhi) {
		best, value = hi, fhi
	}
	r := Root[T]{Root: best, Value: value, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations}
	if opts.Converged(lo, hi, best) {
		r.Stop = StopTolerance
		return r, 0, true
	}
	mid := midpoint(lo, hi)
	if lo >= mid || mid >= hi {
		r.Stop = StopNoProgress
		return r, mid, true
	}
	return r, mid, false
}

// riddersFit is the scaled exponential correction. A zero denominator bisects.
func riddersFit[T Float](lo, flo, fhi, mid, fm T) (candidate, pivot T) {
	scale := fmax(fmax(fabs(fm), fabs(flo)), fabs(fhi))
	u, v, w := fm/scale, flo/scale, fhi/scale
	denominator := sqrt(T(u*u) - T(v*w))
	direction := T(-1)
	if flo > fhi {
		direction = 1
	}
	return T((mid-lo)*(direction*(u/denominator))) + mid, denominator
}
