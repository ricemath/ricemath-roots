package roots

// ITP finds a root by interpolation, truncation and projection, with kappa2 = 2,
// n0 = 1 and kappa1 = 0.2 / the initial width. Each iteration evaluates f once.
// It returns the shared input, sign, nonfinite-value and iteration-limit errors.
// With default options, f(x) = x - 1 on [-Max, Max] reaches the iteration limit.
func ITP[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error) {
	var evaluations, iterations uint32
	s, err := start(f, a, b, opts, &evaluations)
	if err != nil {
		return Root[T]{}, err
	}
	if s.done != nil {
		return *s.done, nil
	}
	lo, hi, flo, fhi := s.Lo, s.Hi, s.FLo, s.FHi
	initialHalf := itpHalf(lo, hi)
	eps := opts.Xtol * T(0.5)
	if opts.Xtol == 0 {
		eps = epsilon[T]() * fmax(fabs(lo), fabs(hi)) * T(0.5)
	}
	eps = fmax(eps, nextUp(T(0)))
	budget := eps
	for budget < initialHalf {
		budget = fmin(budget*2, maxValue[T]())
	}
	budget = fmin(budget*2, maxValue[T]())
	for {
		x, fx := lo, flo
		if fabs(flo) > fabs(fhi) {
			x, fx = hi, fhi
		}
		r := Root[T]{Root: x, Value: fx, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations}
		if opts.Converged(lo, hi, x) {
			r.Stop = StopTolerance
			return r, nil
		}
		mid := midpoint(lo, hi)
		if mid <= lo || mid >= hi {
			r.Stop = StopNoProgress
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{Best: x, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
		}
		candidate := itpCandidate(lo, hi, flo, fhi, initialHalf, budget, mid)
		iterations++
		value, e := eval(f, candidate, &evaluations)
		if e != nil {
			return Root[T]{}, e
		}
		if value == 0 {
			r.Root, r.Value, r.Iterations, r.Evaluations, r.Stop = candidate, value, iterations, evaluations, StopExactZero
			return r, nil
		}
		if oppositeSigns(flo, value) {
			hi, fhi = candidate, value
		} else {
			lo, flo = candidate, value
		}
		budget *= T(0.5)
	}
}

func itpHalf[T Float](lo, hi T) T {
	if width := hi - lo; isFinite(width) {
		return width * T(0.5)
	}
	return T(hi*0.5) - T(lo*0.5)
}

func itpCandidate[T Float](lo, hi, flo, fhi, initialHalf, budget, mid T) T {
	half := itpHalf(lo, hi)
	scale := fmax(fabs(flo), fabs(fhi))
	left, right := fabs(flo)/scale, fabs(fhi)/scale
	fraction := left / (left + right)
	interpolated := T(lo*(1-fraction)) + T(hi*fraction)
	k := 0.4 // Convert the float64 value, matching Rust from_f64.
	delta := T(k) * (half / initialHalf) * half
	offset := mid - interpolated
	truncated := interpolated + copysign(fmin(delta, fabs(offset)), offset)
	radius := fmax(budget-half, 0)
	offset = truncated - mid
	candidate := mid + copysign(fmin(fabs(offset), radius), offset)
	candidate = fmin(fmax(candidate, nextUp(lo)), nextDown(hi))
	return candidate
}
