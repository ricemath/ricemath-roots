package roots

import "math"

// Complex is a complex number as a pair of real numbers: Re + i Im.
type Complex[T Float] struct{ Re, Im T }

// SmallRoots holds the roots of a quadratic (2) or a cubic (3) as real and imaginary parts.
// A complex pair has the positive imaginary part first.
type SmallRoots[T Float] struct{ Re, Im []T }

func (a Complex[T]) isZero() bool { return a.Re == 0 && a.Im == 0 }
func (a Complex[T]) add(o Complex[T]) Complex[T] {
	return Complex[T]{a.Re + o.Re, a.Im + o.Im}
}

func (a Complex[T]) sub(o Complex[T]) Complex[T] {
	return Complex[T]{a.Re - o.Re, a.Im - o.Im}
}

func (a Complex[T]) mul(o Complex[T]) Complex[T] {
	return Complex[T]{T(a.Re*o.Re) - T(a.Im*o.Im), T(a.Re*o.Im) + T(a.Im*o.Re)}
}

func (a Complex[T]) div(d Complex[T]) Complex[T] {
	if fabs(d.Re) >= fabs(d.Im) {
		r := d.Im / d.Re
		den := d.Re + T(d.Im*r)
		return Complex[T]{(a.Re + T(a.Im*r)) / den, (a.Im - T(a.Re*r)) / den}
	}
	r := d.Re / d.Im
	den := T(d.Re*r) + d.Im
	return Complex[T]{(T(a.Re*r) + a.Im) / den, (T(a.Im*r) - a.Re) / den}
}
func (a Complex[T]) abs() T { return T(math.Hypot(float64(a.Re), float64(a.Im))) }
func (a Complex[T]) finite() bool {
	return isFinite(a.Re) && isFinite(a.Im)
}
func (a Complex[T]) conj() Complex[T] { return Complex[T]{a.Re, -a.Im} }

func badInput(reason string) error { return &InvalidInputError{Reason: reason} }

// idx is the hull index that a slot holds (the slot stores the index as a float).
func idx[T Float](t T, limit int) int {
	for i := 0; i <= limit; i++ {
		if T(i) >= t {
			return i
		}
	}
	return limit
}

// QuadraticRoots gives the two roots of a x^2 + b x + c without cancellation.
// The coefficients are finite and a is not 0. For a real pair the roots are in ascending order.
// For a complex pair the positive imaginary part is first.
// It returns *InvalidInputError for a bad coefficient.
func QuadraticRoots[T Float](a, b, c T) (SmallRoots[T], error) {
	if !isFinite(a) || !isFinite(b) || !isFinite(c) {
		return SmallRoots[T]{}, badInput("the coefficients must be finite")
	}
	if a == 0 {
		return SmallRoots[T]{}, badInput("the leading coefficient must not be 0")
	}
	m := fmax(fmax(fabs(a), fabs(b)), fabs(c))
	_, e := math.Frexp(float64(m))
	a, b, c = T(math.Ldexp(float64(a), -e)), T(math.Ldexp(float64(b), -e)), T(math.Ldexp(float64(c), -e))
	if a == 0 {
		return SmallRoots[T]{}, badInput("the leading coefficient is too small against b and c")
	}
	fourA := 4 * a
	p := T(b * b)
	dp := fma(b, b, -p)
	w := T(fourA * c)
	dw := fma(fourA, c, -w)
	d := (p - w) + (dp - dw)
	if d < 0 {
		re := -b / (2 * a)
		im := sqrt(-d) / (2 * fabs(a))
		return SmallRoots[T]{Re: []T{re, re}, Im: []T{im, -im}}, nil
	}
	q := -(b + copysign(sqrt(d), b)) * 0.5
	var x1, x2 T
	if q != 0 {
		x1, x2 = q/a, c/q
	}
	if x1 > x2 {
		x1, x2 = x2, x1
	}
	return SmallRoots[T]{Re: []T{x1, x2}, Im: []T{0, 0}}, nil
}

func fma[T Float](x, y, z T) T { return T(math.FMA(float64(x), float64(y), float64(z))) }

// CubicRoots gives the three roots of a x^3 + b x^2 + c x + d: one real root, then the quadratic.
// The real root comes first. It returns *InvalidInputError for a bad coefficient.
func CubicRoots[T Float](a, b, c, d T) (SmallRoots[T], error) {
	if !isFinite(a) || !isFinite(b) || !isFinite(c) || !isFinite(d) {
		return SmallRoots[T]{}, badInput("the coefficients must be finite")
	}
	if a == 0 {
		return SmallRoots[T]{}, badInput("the leading coefficient must not be 0")
	}
	b, c, d = b/a, c/a, d/a
	radius := 1 + fmax(fmax(fabs(b), fabs(c)), fabs(d))
	if !isFinite(radius) {
		return SmallRoots[T]{}, badInput("the coefficients are too large for a cubic")
	}
	f := func(x T) T { return T(T(T(x+b)*x+c)*x) + d }
	opts := DefaultOptions[T]()
	opts.Xtol, opts.MaxIter = 0, 400
	found, err := Brent(f, -radius, radius, opts)
	if err != nil {
		return SmallRoots[T]{}, err
	}
	r := polish(found.Root, b, c, d)
	q1 := b + r
	byProduct := c + T(r*q1)
	q0 := byProduct
	if r != 0 && fabs(T(r*q1)) > fabs(c) {
		q0 = -d / r
	}
	s, err := QuadraticRoots(T(1), q1, q0)
	if err != nil {
		return SmallRoots[T]{}, err
	}
	out := SmallRoots[T]{Re: []T{r, s.Re[0], s.Re[1]}, Im: []T{0, s.Im[0], s.Im[1]}}
	if out.Im[1] != 0 {
		// The pair is complex: refine one root of it against the whole cubic, keep the conjugate.
		z := refine([]T{d, c, b, 1}, Complex[T]{out.Re[1], out.Im[1]})
		out.Re = []T{r, z.Re, z.Re}
		out.Im = []T{0, z.Im, -z.Im}
	}
	return out, nil
}

// refine makes two guarded complex Newton steps; a step is kept only when |p| does not grow.
func refine[T Float](c []T, z Complex[T]) Complex[T] {
	for range 2 {
		ratio, _ := newtonRatio(c, z)
		next := z.sub(ratio)
		pn, _, _ := horner(c, false, next)
		pz, _, _ := horner(c, false, z)
		if next.finite() && pn.abs() <= pz.abs() {
			z = next
		}
	}
	return z
}

// polish makes two guarded Newton steps on x^3 + b x^2 + c x + d.
func polish[T Float](x, b, c, d T) T {
	for range 2 {
		f := T(T(T(x+b)*x+c)*x) + d
		df := T(T(3*x+2*b)*x) + c
		nx := x - f/df
		nf := T(T(T(nx+b)*nx+c)*nx) + d
		if isFinite(nx) && fabs(nf) <= fabs(f) {
			x = nx
		}
	}
	return x
}

// PolynomialRootsWorkLen is the length of the work slice that PolynomialRoots needs for a
// polynomial of the given degree (1 or more): 3 * (degree + 1).
func PolynomialRootsWorkLen(degree int) int { return 3 * (degree + 1) }

// horner gives the value, the derivative and the error-bound sum of a polynomial at z.
// With rev the coefficients are read in reverse order.
func horner[T Float](c []T, rev bool, z Complex[T]) (val, deriv Complex[T], bound T) {
	n := len(c) - 1
	coef := func(i int) T {
		if rev {
			return c[n-i]
		}
		return c[i]
	}
	az := z.abs()
	p := Complex[T]{coef(n), 0}
	var dp Complex[T]
	b := fabs(coef(n))
	for i := n - 1; i >= 0; i-- {
		dp = dp.mul(z).add(p)
		p = p.mul(z)
		p.Re += coef(i)
		b = T(b*az) + fabs(coef(i))
	}
	return p, dp, b
}

// newtonRatio gives p(z) / p'(z) and whether |p(z)| is at or below the running error bound.
// For |z| > 1 the reversed polynomial is used at 1 / z.
func newtonRatio[T Float](c []T, z Complex[T]) (Complex[T], bool) {
	n := len(c) - 1
	nt := T(n)
	tol := T(T(4*nt) * epsilon[T]())
	one := Complex[T]{1, 0}
	if z.abs() <= 1 {
		p, dp, b := horner(c, false, z)
		if p.isZero() {
			return Complex[T]{}, true
		}
		return p.div(dp), p.abs() <= T(tol*b)
	}
	w := one.div(z)
	q, dq, b := horner(c, true, w)
	if q.isZero() {
		return Complex[T]{}, true
	}
	den := Complex[T]{nt, 0}.mul(q).sub(w.mul(dq))
	return z.mul(q).div(den), q.abs() <= T(tol*b)
}

// upperHull stores the indices of the upper convex hull of (i, ln |c_i|) in hull.
// It returns the number of hull points.
func upperHull[T Float](c, lnv, hull []T) int {
	count := 0
	for i, ci := range c {
		if ci == 0 {
			continue
		}
		lnv[i] = T(math.Log(float64(fabs(ci))))
		for count >= 2 {
			i0, i1 := idx(hull[count-2], len(c)), idx(hull[count-1], len(c))
			x0, y0 := T(i0), lnv[i0]
			x1, y1 := T(i1), lnv[i1]
			x2, y2 := T(i), lnv[i]
			if T(T(x1-x0)*T(y2-y0))-T(T(y1-y0)*T(x2-x0)) >= 0 {
				count--
			} else {
				break
			}
		}
		hull[count] = T(i)
		count++
	}
	return count
}

// startValues puts points on circles with radii from the hull, at an angle offset.
func startValues[T Float](c []T, z []Complex[T], lnv, hull []T) {
	m := len(c) - 1
	count := upperHull(c, lnv, hull)
	offset := T(0.7)
	pos := 0
	for h := 1; h < count; h++ {
		k0, k1 := idx(hull[h-1], len(c)), idx(hull[h], len(c))
		u := k1 - k0
		slope := (lnv[k0] - lnv[k1]) / T(u)
		r := T(math.Exp(float64(slope)))
		for j := range u {
			frac := T(j) / T(u)
			shift := T(k0) / T(m)
			ang := T(T(2*math.Pi)*T(frac+T(shift*0.5))) + offset
			z[pos] = Complex[T]{T(r * T(math.Cos(float64(ang)))), T(r * T(math.Sin(float64(ang))))}
			pos++
		}
	}
}

// aberthStep makes one Aberth update of root k.
func aberthStep[T Float](z []Complex[T], k int, nk Complex[T]) {
	zk := z[k]
	one := Complex[T]{1, 0}
	var s Complex[T]
	for j, zj := range z {
		if j != k {
			s = s.add(one.div(zk.sub(zj)))
		}
	}
	w := nk.div(one.sub(nk.mul(s)))
	if w.finite() {
		z[k] = zk.sub(w)
		return
	}
	// A step that is not finite (a repeated point, or p' = 0): move by a fixed small step.
	step := T(sqrt(epsilon[T]()) * (zk.abs() + 1))
	z[k] = zk.add(Complex[T]{T(0.6 * step), T(0.8 * step)})
}

// snapReal pairs the roots into exact conjugates and sets Im to 0 where the real point passes.
func snapReal[T Float](c []T, z []Complex[T], flags []T) {
	for k, zk := range z {
		if zk.Im != 0 {
			if _, ok := newtonRatio(c, Complex[T]{zk.Re, 0}); ok {
				z[k] = Complex[T]{zk.Re, 0}
			}
		}
		flags[k] = 0
	}
	for k := range z {
		zk := z[k]
		if zk.Im <= 0 || flags[k] != 0 {
			continue
		}
		target := zk.conj()
		best, bestDist := -1, T(0)
		for j, zj := range z {
			if zj.Im < 0 && flags[j] == 0 {
				dist := zj.sub(target).abs()
				if best < 0 || dist < bestDist {
					best, bestDist = j, dist
				}
			}
		}
		if best >= 0 {
			zj := z[best]
			rk, _ := newtonRatio(c, zk)
			rj, _ := newtonRatio(c, zj)
			base := zj.conj()
			if rk.abs() <= rj.abs() {
				base = zk
			}
			z[k], z[best] = base, base.conj()
			flags[k], flags[best] = 1, 1
		}
	}
}

// PolynomialRoots finds all roots of a polynomial with real coefficients (Aberth-Ehrlich).
//
// coefficients has the constant term first (ascending powers), at least 2 elements, all finite,
// and the last one is not 0. roots has exactly len(coefficients)-1 elements and receives the
// roots; roots at 0 (leading zeros of the list) come last. work has at least
// [PolynomialRootsWorkLen] elements. Only opts.MaxIter is read. It returns the number of sweeps.
// It returns *InvalidInputError for a wrong length, a bad coefficient or bad options, and
// *IterationLimitError when a root does not stop within MaxIter sweeps.
func PolynomialRoots[T Float](coefficients []T, roots []Complex[T], work []T, opts Options[T]) (uint32, error) {
	if err := opts.Validate(); err != nil {
		return 0, err
	}
	n := len(coefficients) - 1
	if n <= 0 || len(roots) != n || len(work) < PolynomialRootsWorkLen(n) {
		return 0, badInput("need 2 or more coefficients, n roots and a work slice")
	}
	for _, x := range coefficients {
		if !isFinite(x) {
			return 0, badInput("the coefficients must be finite, the last one not 0")
		}
	}
	if coefficients[n] == 0 {
		return 0, badInput("the coefficients must be finite, the last one not 0")
	}
	s := 0
	for s < len(coefficients) && coefficients[s] == 0 {
		s++
	}
	c := coefficients[s:]
	m := n - s
	for i := m; i < n; i++ {
		roots[i] = Complex[T]{}
	}
	if m == 0 {
		return 0, nil
	}
	z := roots[:m]
	if m == 1 {
		z[0] = Complex[T]{-c[0] / c[1], 0}
		return 0, nil
	}
	lnv := work[:m+1]
	hull := work[m+1 : 2*(m+1)]
	flags := work[2*(m+1):]
	startValues(c, z, lnv, hull)
	used, err := sweeps(c, z, flags, opts.MaxIter)
	if err != nil {
		return 0, err
	}
	snapReal(c, z, flags)
	return used, nil
}

// sweeps runs the iteration; the flags mark the roots that stopped.
func sweeps[T Float](c []T, z []Complex[T], flags []T, maxIter uint32) (uint32, error) {
	for i := range flags {
		flags[i] = 0
	}
	var worst T
	for it := uint32(0); it <= maxIter; it++ {
		allDone := true
		worst = 0
		for k := range z {
			if flags[k] != 0 {
				continue
			}
			nk, ok := newtonRatio(c, z[k])
			if ok {
				flags[k] = 1
				continue
			}
			allDone = false
			p, _, _ := horner(c, false, z[k])
			worst = fmax(worst, p.abs())
			if it < maxIter {
				aberthStep(z, k, nk)
			}
		}
		if allDone {
			return it, nil
		}
	}
	evals := uint64(maxIter) * uint64(len(z))
	if evals > math.MaxUint32 {
		evals = math.MaxUint32
	}
	return 0, &IterationLimitError[T]{Best: worst, Iterations: maxIter, Evaluations: uint32(evals)}
}

// PolynomialRootErrors gives, for each root, the bound n |p(z) / p'(z)| of the distance to the
// nearest true root. coefficients is as in [PolynomialRoots]; roots and errors have
// len(coefficients)-1 elements each. errors[k] is 0 when p(z) is exactly 0, and +Inf when
// p'(z) = 0 and p(z) is not. It returns *InvalidInputError for a wrong length or a bad coefficient.
func PolynomialRootErrors[T Float](coefficients []T, roots []Complex[T], errors []T) error {
	n := len(coefficients) - 1
	if n <= 0 || len(roots) != n || len(errors) != n {
		return badInput("need 2 or more coefficients and n roots and n errors")
	}
	for _, x := range coefficients {
		if !isFinite(x) {
			return badInput("the coefficients must be finite, the last one not 0")
		}
	}
	if coefficients[n] == 0 {
		return badInput("the coefficients must be finite, the last one not 0")
	}
	nt := T(n)
	for k, z := range roots {
		ratio, _ := newtonRatio(coefficients, z)
		r := ratio.abs()
		if math.IsNaN(float64(r)) {
			errors[k] = T(math.Inf(1))
		} else {
			errors[k] = T(nt * r)
		}
	}
	return nil
}
