package roots

// Bisect finds a root in [a, b] (either order) by halving a sign-changing bracket.
// The estimate is the end with the smaller absolute function value.
// It returns *InvalidInputError for invalid options or nonfinite ends,
// *NoSignChangeError[T] for equal signs, *NonFiniteValueError[T] for a
// nonfinite function value, or *IterationLimitError[T] on exhausting MaxIter.
// Usage: r, err := roots.Bisect(f, 0.0, 2.0, roots.DefaultOptions[float64]()).
func Bisect[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error) {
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
		x, fx := lo, flo
		if fabs(flo) > fabs(fhi) {
			x, fx = hi, fhi
		}
		r := Root[T]{
			Root: x, Value: fx, Bracket: [2]T{lo, hi},
			Iterations: iterations, Evaluations: evaluations,
		}
		if opts.Converged(lo, hi, x) {
			r.Stop = StopTolerance
			return r, nil
		}
		m := midpoint(lo, hi)
		if !(lo < m && m < hi) {
			r.Stop = StopNoProgress
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{
				Best: x, Bracket: r.Bracket,
				Iterations: iterations, Evaluations: evaluations,
			}
		}
		iterations++
		fm, err := eval(f, m, &evaluations)
		if err != nil {
			return Root[T]{}, err
		}
		if fm == 0 {
			return Root[T]{
				Root: m, Value: fm, Bracket: [2]T{lo, hi},
				Iterations: iterations, Evaluations: evaluations, Stop: StopExactZero,
			}, nil
		}
		if oppositeSigns(flo, fm) {
			hi, fhi = m, fm
		} else {
			lo, flo = m, fm
		}
	}
}
