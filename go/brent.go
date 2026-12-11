package roots

import "math"

// Brent finds a root using safeguarded secant and inverse quadratic steps.
// It accepts either endpoint order and reports the same errors as Bisect.
func Brent[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error) {
	var evaluations, iterations uint32
	s, err := start(f, a, b, opts, &evaluations)
	if err != nil {
		return Root[T]{}, err
	}
	if s.done != nil {
		return *s.done, nil
	}
	a, b, fa, fb := s.Lo, s.Hi, s.FLo, s.FHi
	c, fc := a, fa
	step, previousStep := b-a, b-a
	interpolationWidth := T(math.Inf(1))
	for {
		if !oppositeSigns(fb, fc) {
			c, fc = a, fa
			step = b - a
			previousStep = step
		}
		if fabs(fc) < fabs(fb) {
			a, fa = b, fb
			b, fb, c, fc = c, fc, b, fb
		}
		lo, hi := fmin(b, c), fmax(b, c)
		r := Root[T]{Root: b, Value: fb, Bracket: [2]T{lo, hi}, Iterations: iterations, Evaluations: evaluations}
		if opts.Converged(lo, hi, b) {
			r.Stop = StopTolerance
			return r, nil
		}
		if nextUp(lo) == hi {
			r.Stop = StopNoProgress
			return r, nil
		}
		if iterations == opts.MaxIter {
			return Root[T]{}, &IterationLimitError[T]{Best: b, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations}
		}
		mid := midpoint(b, c)
		half := mid - b
		minStep := opts.Tolerance(b) * 0.5
		step, previousStep, interpolationWidth = brentStep(a, b, c, fa, fb, fc, step, previousStep, interpolationWidth, half, minStep, opts, iterations)
		x := brentNext(b, c, step, minStep, half, lo, hi, mid)
		iterations++
		fx, err := eval(f, x, &evaluations)
		if err != nil {
			return Root[T]{}, err
		}
		if fx == 0 {
			return Root[T]{Root: x, Value: fx, Bracket: r.Bracket, Iterations: iterations, Evaluations: evaluations, Stop: StopExactZero}, nil
		}
		a, fa, b, fb = b, fb, x, fx
	}
}

func brentProposal[T Float](a, b, c, fa, fb, fc T) T {
	scale := fmax(fmax(fabs(fa), fabs(fb)), fabs(fc))
	ya, yb, yc := fa/scale, fb/scale, fc/scale
	if a == c {
		return (c - b) * (yb / (yb - yc))
	}
	return T((a-b)*(yb/(yb-ya))*(yc/(yc-ya))) + T((c-b)*(yb/(yb-yc))*(ya/(ya-yc)))
}

func brentNext[T Float](b, c, step, minStep, half, lo, hi, mid T) T {
	if fabs(step) < minStep {
		step = copysign(minStep, half)
	}
	x := b + step
	if x == b {
		x = nextDown(b)
		if b < c {
			x = nextUp(b)
		}
	}
	if lo >= x || x >= hi {
		x = mid
	}
	return x
}

func brentStep[T Float](a, b, c, fa, fb, fc, step, previousStep, interpolationWidth, half, minStep T, opts Options[T], iterations uint32) (nextStep, nextPrevious, nextWidth T) {
	width := fabs(c - b)
	halvings := ceil(log2T(width / opts.Xtol))
	reserve := opts.Xtol > 0 && T(opts.MaxIter-iterations) <= halvings+2
	proposal := T(math.NaN())
	if fabs(previousStep) > minStep && !reserve && fabs(fa) > fabs(fb) && width <= T(interpolationWidth*0.5) {
		proposal = brentProposal(a, b, c, fa, fb, fc)
	}
	limit := fmin(T(1.5*fabs(half))-T(minStep*0.5), T(fabs(previousStep)*0.5))
	if isFinite(proposal) && fabs(proposal) < limit && proposal*half > 0 {
		interpolationWidth = width
		previousStep, step = step, proposal
	} else {
		interpolationWidth = T(math.Inf(1))
		step, previousStep = half, half
	}
	return step, previousStep, interpolationWidth
}
