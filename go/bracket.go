package roots

import "errors"

// ExpandBracket widens [a,b] about its fixed center, using at most 2+2*maxSteps calls.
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
	var noSign *NoSignChangeError[T]
	if !errors.As(err, &noSign) {
		return bracket, err
	}
	lo, hi, flo, fhi := noSign.Lo, noSign.Hi, noSign.FLo, noSign.FHi
	center := midpoint(lo, hi)
	for step := uint32(0); step < maxSteps; step++ {
		lo = center - T(factor*(center-lo))
		hi = center + T(factor*(hi-center))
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
