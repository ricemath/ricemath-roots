package roots

// ExpandBracket widens [a,b] about its fixed centre until an endpoint is zero
// or the signs differ. Each step evaluates both ends, at most 2+2*maxSteps
// calls in total. Invalid factors and nonfinite ends return ErrInvalidInput;
// nonfinite values return ErrNonFiniteValue, and exhaustion returns
// *NoSignChangeError[T] with the last interval.
func ExpandBracket[T Float](f func(T) T, a, b, factor T, maxSteps uint32) (Bracket[T], error) {
	if !isFinite(factor) || factor <= 1 {
		return Bracket[T]{}, &InvalidInputError{Reason: "factor must be finite and greater than one"}
	}
	var evaluations uint32
	s, err := start(f, a, b, DefaultOptions[T](), &evaluations)
	var bracket Bracket[T]
	if err == nil {
		if s.done != nil {
			r := s.done
			return Bracket[T]{Lo: r.Root, Hi: r.Root, FLo: r.Value, FHi: r.Value, Evaluations: evaluations}, nil
		}
		return s.Bracket, nil
	}
	noSign, ok := err.(*NoSignChangeError[T])
	if !ok {
		return bracket, err
	}
	lo, hi, flo, fhi := noSign.Lo, noSign.Hi, noSign.FLo, noSign.FHi
	centre := midpoint(lo, hi)
	for step := uint32(0); step < maxSteps; step++ {
		lo = centre - T(factor*(centre-lo))
		hi = centre + T(factor*(hi-centre))
		if !isFinite(lo) || !isFinite(hi) {
			return bracket, &InvalidInputError{Reason: "the expanded bracket ends must be finite"}
		}
		flo, err = eval(f, lo, &evaluations)
		if err != nil {
			return bracket, err
		}
		fhi, err = eval(f, hi, &evaluations)
		if err != nil {
			return bracket, err
		}
		if flo == 0 || fhi == 0 || oppositeSigns(flo, fhi) {
			return Bracket[T]{Lo: lo, Hi: hi, FLo: flo, FHi: fhi, Evaluations: evaluations}, nil
		}
	}
	return bracket, &NoSignChangeError[T]{Lo: lo, Hi: hi, FLo: flo, FHi: fhi}
}
