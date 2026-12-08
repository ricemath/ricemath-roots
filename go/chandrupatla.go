package roots

// Chandrupatla finds a root by inverse quadratic interpolation or the midpoint.
// Two evaluations read the ends, then each iteration evaluates the function once.
// It returns *InvalidInputError for invalid options or nonfinite ends,
// *NoSignChangeError[T] when the ends do not bracket a root,
// *NonFiniteValueError[T] for a nonfinite function value, or
// *IterationLimitError[T] when the iteration budget is exhausted.
// With otherwise default options, f(x) = x - 1 on [-Max, Max], or f(x) = x - 0.3
// on [0, 1] with MaxIter = 1, returns *IterationLimitError[T].
func Chandrupatla[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error) {
	var evaluations, iterations uint32
	s, err := start(f, a, b, opts, &evaluations)
	if err != nil {
		return Root[T]{}, err
	}
	if s.done != nil {
		return *s.done, nil
	}
	// a is the newest point, b the opposite-sign end, and c the discarded end.
	a, b, fa, fb := s.Hi, s.Lo, s.FHi, s.FLo
	c, fc := b, fb
	for {
		lo, hi := a, b
		if a > b {
			lo, hi = b, a
		}
		x, fx := a, fa
		if fabs(fa) > fabs(fb) {
			x, fx = b, fb
		}
		r := Root[T]{Root: x, Value: fx, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations}
		if opts.Converged(lo, hi, x) {
			r.Stop = StopTolerance
			return r, nil
		}
		if nextUp(lo) == hi {
			r.Stop = StopNoProgress
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{Best: x, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
		}
		next := chandrupatlaNext(a, b, c, fa, fb, fc, lo, hi, x, opts)
		iterations++
		value, err := eval(f, next, &evaluations)
		if err != nil {
			return Root[T]{}, err
		}
		if value == 0 {
			r.Root, r.Value, r.Iterations, r.Evaluations, r.Stop = next, value, iterations, evaluations, StopExactZero
			return r, nil
		}
		if oppositeSigns(fa, value) {
			c, fc = b, fb
			b, fb = a, fa
		} else {
			c, fc = a, fa
		}
		a, fa = next, value
	}
}

// chandrupatlaNext is the inverse-quadratic parameter, or the midpoint when that step is rejected.
func chandrupatlaNext[T Float](a, b, c, fa, fb, fc, lo, hi, x T, opts Options[T]) T {
	half := T(0.5)
	t := half
	scale := fmax(fmax(fabs(fa), fabs(fb)), fabs(fc))
	ya, yb, yc := fa/scale, fb/scale, fc/scale
	xi := (a - b) / (c - b)
	phi := (ya - yb) / (yc - yb)
	if xi > 0 && xi < 1 && phi > 1-sqrt(1-xi) && phi < sqrt(xi) {
		quad := T(ya/(ya-yb)*(yc/(yc-yb))) + T((c-a)/(b-a)*(ya/(ya-yc))*(yb/(yb-yc)))
		if isFinite(quad) && quad > 0 && quad < 1 {
			t = quad
		}
	}
	margin := (opts.Tolerance(x) / (hi - lo)) * half
	t = fmin(fmax(t, margin), 1-margin)
	next := midpoint(a, b)
	if t != half {
		next = T(a*(1-t)) + T(b*t)
	}
	if next <= lo {
		return nextUp(lo)
	}
	if next >= hi {
		return nextDown(hi)
	}
	return next
}
