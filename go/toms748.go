package roots

import "math"

type point[T Float] struct{ x, y T }

// Scale ordinates before forming secant ratios.
func secant[T Float](a, b point[T]) T {
	scale := fmax(fabs(a.y), fabs(b.y))
	fa, fb := a.y/scale, b.y/scale
	t := -fa / (fb - fa)
	return T((1-t)*a.x) + T(t*b.x)
}

// Neville interpolation of x(f) at zero; close ordinates disable the cubic.
func inverseCubic[T Float](points [4]point[T]) T {
	var scale T
	for _, p := range points {
		scale = fmax(scale, fabs(p.y))
	}
	var x, y [4]T
	for i, p := range points {
		x[i], y[i] = p.x, p.y/scale
	}
	for order := 1; order < 4; order++ {
		for i := 0; i < 3 && i < 4-order; i++ {
			delta := y[i+order] - y[i]
			if fabs(delta) <= 32*epsilon[T]()*fmax(fabs(y[i]), fabs(y[i+order])) {
				return T(math.NaN())
			}
			x[i] = x[i] + T((x[i]-x[i+1])*(y[i]/delta))
		}
	}
	return x[0]
}

// Newton steps on the quadratic in normalized bracket coordinates.
func quadratic[T Float](a, b, d point[T], steps uint32) T {
	scale := fmax(fmax(fabs(a.y), fabs(b.y)), fabs(d.y))
	fa, fb, fd := a.y/scale, b.y/scale, d.y/scale
	td := (d.x - a.x) / (b.x - a.x)
	slope := fb - fa
	curvature := ((fd-fb)/(td-1) - slope) / td
	var t T
	if oppositeSigns(curvature, fa) {
		t = 1
	}
	for range steps {
		value := fa + T(t*(slope+T(curvature*(t-1))))
		derivative := slope + T(curvature*(T(2*t)-1))
		t -= value / derivative
	}
	return T((1-t)*a.x) + T(t*b.x)
}

// TOMS748 encloses a zero with two interpolation steps per cycle, a
// double-length secant step and bisection when the cycle has not halved the width.
// It accepts either endpoint order and returns the shared solver errors.
func TOMS748[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error) {
	var evaluations, iterations uint32
	s, err := start(f, a, b, opts, &evaluations)
	if err != nil {
		return Root[T]{}, err
	}
	if s.done != nil {
		return *s.done, nil
	}
	lo, hi := point[T]{s.Lo, s.FLo}, point[T]{s.Hi, s.FHi}
	var d, e *point[T]
	phase := uint32(0)
	var oldHalf T
	for {
		best := lo
		if fabs(lo.y) > fabs(hi.y) {
			best = hi
		}
		r := Root[T]{Root: best.x, Value: best.y, Bracket: [2]T{lo.x, hi.x}, Iterations: iterations, Evaluations: evaluations}
		if opts.Converged(lo.x, hi.x, best.x) {
			r.Stop = StopTolerance
			return r, nil
		}
		if nextUp(lo.x) >= hi.x {
			r.Stop = StopNoProgress
			return r, nil
		}
		if phase == 4 && hi.x-lo.x <= oldHalf {
			phase = 1
			continue
		}
		if phase <= 1 {
			if iterations == opts.MaxIter {
				return Root[T]{}, &IterationLimitError[T]{Best: best.x, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
			}
			iterations++
			oldHalf = T(hi.x*0.5) - T(lo.x*0.5)
		}
		x := tomsCandidate(lo, hi, d, e, best, phase, opts)
		fx, err := eval(f, x, &evaluations)
		if err != nil {
			return Root[T]{}, err
		}
		if fx == 0 {
			r.Root, r.Value, r.Iterations, r.Evaluations, r.Stop = x, fx, iterations, evaluations, StopExactZero
			return r, nil
		}
		e = d
		lo, hi, d = tomsUpdate(lo, hi, x, fx)
		if phase == 0 || phase == 4 {
			phase = 1
		} else {
			phase++
		}
	}
}

func tomsCandidate[T Float](a, b point[T], d, e *point[T], best point[T], phase uint32, opts Options[T]) T {
	mid := midpoint(a.x, b.x)
	x := mid
	switch phase {
	case 0:
		x = secant(a, b)
	case 1, 2:
		x = T(math.NaN())
		if d != nil && e != nil {
			x = inverseCubic([4]point[T]{a, b, *d, *e})
		}
		if x <= a.x || x >= b.x || !isFinite(x) {
			if d != nil {
				x = quadratic(a, b, *d, phase+1)
			} else {
				x = secant(a, b)
			}
		}
	case 3:
		step := 2 * (secant(a, b) - best.x)
		half := T(b.x*0.5) - T(a.x*0.5)
		if fabs(step) <= half && fabs(step) >= half*T(0.5) {
			x = best.x + step
		}
	}
	if !isFinite(x) || x < a.x || x > b.x {
		x = mid
	}
	margin := fmin(opts.Tolerance(best.x)*T(0.5), (T(b.x*0.5)-T(a.x*0.5))*T(0.5))
	return fmin(fmax(x, fmax(a.x+margin, nextUp(a.x))), fmin(b.x-margin, nextDown(b.x)))
}

func tomsUpdate[T Float](lo, hi point[T], x, fx T) (point[T], point[T], *point[T]) {
	discarded := lo
	if oppositeSigns(lo.y, fx) {
		discarded, hi = hi, point[T]{x, fx}
	} else {
		lo = point[T]{x, fx}
	}
	return lo, hi, &discarded
}
