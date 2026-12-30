package roots

import (
	"errors"
	"math"
	"math/big"
)

// MaxDegree is the highest degree that the real-root-count functions accept.
const MaxDegree = 30

const sturmLen = MaxDegree + 1

// ErrOverflow is the sentinel of OverflowError.
var ErrOverflow = errors.New("integer overflow in exact arithmetic")

// OverflowError says that a 128-bit signed integer operation of the exact arithmetic overflowed.
// The result is not known; no wrong number is given.
type OverflowError struct{}

func (*OverflowError) Error() string { return "integer overflow in exact arithmetic" }

// Is reports whether target is ErrOverflow.
func (*OverflowError) Is(target error) bool { return target == ErrOverflow }

// Interval is a half-open interval (Lo, Hi] of x. A root exactly at a dyadic end is the point interval (x, x).
type Interval struct{ Lo, Hi float64 }

// RefinedRoot is a refined root and the width of the final bracket, both in the unit of x.
type RefinedRoot struct{ Root, Width float64 }

var (
	i128Max = new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1))
	i128Min = new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
)

type spoly []*big.Int // sturmLen entries, constant term first, never nil

func newSPoly() spoly {
	p := make(spoly, sturmLen)
	for i := range p {
		p[i] = new(big.Int)
	}
	return p
}

func (p spoly) clone() spoly {
	q := make(spoly, sturmLen)
	for i := range q {
		q[i] = new(big.Int).Set(p[i])
	}
	return q
}

func bad(reason string) error { return &InvalidInputError{Reason: reason} }

func fit(z *big.Int) (*big.Int, error) {
	if z.Cmp(i128Max) > 0 || z.Cmp(i128Min) < 0 {
		return nil, &OverflowError{}
	}
	return z, nil
}

func mulc(a, b *big.Int) (*big.Int, error) { return fit(new(big.Int).Mul(a, b)) }
func addc(a, b *big.Int) (*big.Int, error) { return fit(new(big.Int).Add(a, b)) }
func subc(a, b *big.Int) (*big.Int, error) { return fit(new(big.Int).Sub(a, b)) }

func (p spoly) degree() int {
	for i := sturmLen - 1; i >= 0; i-- {
		if p[i].Sign() != 0 {
			return i
		}
	}
	return -1
}

func toF64(x *big.Int) float64 {
	m := new(big.Int).Abs(x)
	acc := 0.0
	mask := big.NewInt(0xFFFFFFFF)
	for _, shift := range []uint{96, 64, 32, 0} {
		limb := new(big.Int).And(new(big.Int).Rsh(m, shift), mask).Uint64()
		acc = acc*4294967296.0 + float64(limb)
	}
	if x.Sign() < 0 {
		return -acc
	}
	return acc
}

// primitive divides by the content; the sign stays.
func (p spoly) primitive() {
	g := new(big.Int)
	for _, x := range p {
		g.GCD(nil, nil, g, new(big.Int).Abs(x))
	}
	if g.Cmp(big.NewInt(1)) > 0 {
		for _, x := range p {
			x.Quo(x, g)
		}
	}
}

func sturmLoad(c []*big.Int) (spoly, error) {
	if len(c) == 0 {
		return nil, bad("empty polynomial")
	}
	if len(c) > sturmLen {
		return nil, bad("degree above 30")
	}
	p := newSPoly()
	for i, v := range c {
		p[i].Set(v)
	}
	if p.degree() < 0 {
		return nil, bad("zero polynomial")
	}
	return p, nil
}

func loadI64(c []int64) (spoly, error) {
	if len(c) > sturmLen {
		return nil, bad("degree above 30")
	}
	v := make([]*big.Int, len(c))
	for i, x := range c {
		v[i] = big.NewInt(x)
	}
	return sturmLoad(v)
}

func (p spoly) negate() {
	for _, x := range p {
		x.Neg(x)
	}
}

func derivative(p spoly, d int) (spoly, error) {
	q := newSPoly()
	for k := 1; k <= d; k++ {
		v, err := mulc(p[k], big.NewInt(int64(k)))
		if err != nil {
			return nil, err
		}
		q[k-1].Set(v)
	}
	return q, nil
}

// prem is the sign-correct remainder of a by b (up to a positive factor), made primitive.
func prem(a, b spoly) (spoly, error) {
	n, m := a.degree(), b.degree()
	if n < 0 || m < 0 {
		return nil, bad("zero polynomial in division")
	}
	r := a.clone()
	if n < m {
		r.primitive()
		return r, nil
	}
	lc := b[m]
	s := 1
	for i := n; i >= m; i-- {
		coef := new(big.Int).Set(r[i])
		if coef.Sign() == 0 {
			continue
		}
		s *= lc.Sign()
		shift := i - m
		for j := 0; j <= i; j++ {
			t := new(big.Int)
			if j >= shift {
				v, err := mulc(coef, b[j-shift])
				if err != nil {
					return nil, err
				}
				t = v
			}
			l, err := mulc(lc, r[j])
			if err != nil {
				return nil, err
			}
			v, err := subc(l, t)
			if err != nil {
				return nil, err
			}
			r[j].Set(v)
		}
		r[i].SetInt64(0)
		r.primitive()
	}
	if s < 0 {
		r.negate()
	}
	return r, nil
}

// exactDiv divides a by b; b must divide a.
func exactDiv(a, b spoly) (spoly, error) {
	n, m := a.degree(), b.degree()
	if n < 0 || m < 0 {
		return nil, bad("zero polynomial in division")
	}
	r := a.clone()
	q := newSPoly()
	lead := b[m]
	for i := n; i >= m; i-- {
		top := new(big.Int).Set(r[i])
		if top.Sign() == 0 {
			continue
		}
		f, rem := new(big.Int).QuoRem(top, lead, new(big.Int))
		if rem.Sign() != 0 {
			return nil, &OverflowError{}
		}
		q[i-m].Set(f)
		for j := 0; j <= m; j++ {
			pr, err := mulc(f, b[j])
			if err != nil {
				return nil, err
			}
			v, err := subc(r[i-m+j], pr)
			if err != nil {
				return nil, err
			}
			r[i-m+j].Set(v)
		}
	}
	return q, nil
}

// sqfree gives the square-free part (primitive, sign of the lead kept), its degree and the degree of gcd(p, p').
func sqfree(p spoly) (part spoly, deg, gdeg int, err error) {
	d := p.degree()
	if d < 0 {
		return nil, 0, 0, bad("zero polynomial")
	}
	a := p.clone()
	a.primitive()
	if d == 0 {
		return a, 0, 0, nil
	}
	b, err := derivative(a, d)
	if err != nil {
		return nil, 0, 0, err
	}
	b.primitive()
	x, y := a, b
	var g spoly
	for {
		var r spoly
		r, err = prem(x, y)
		if err != nil {
			return nil, 0, 0, err
		}
		if r.degree() < 0 {
			g = y
			break
		}
		x, y = y, r
	}
	dg := g.degree()
	if dg <= 0 {
		return a, d, 0, nil
	}
	if g[dg].Sign() < 0 {
		g.negate()
	}
	q, err := exactDiv(a, g)
	if err != nil {
		return nil, 0, 0, err
	}
	q.primitive()
	return q, d - dg, dg, nil
}

type sturmSeq struct{ p []spoly }

func buildSeq(c spoly) (*sturmSeq, error) {
	s, d, _, err := sqfree(c)
	if err != nil {
		return nil, err
	}
	seq := &sturmSeq{}
	var prev spoly
	cur := s
	for k := 0; k < sturmLen; k++ {
		seq.p = append(seq.p, cur)
		var next spoly
		if k == 0 {
			if d == 0 {
				break
			}
			d1, err := derivative(s, d)
			if err != nil {
				return nil, err
			}
			d1.primitive()
			next = d1
		} else {
			n, err := prem(prev, cur)
			if err != nil {
				return nil, err
			}
			if n.degree() < 0 {
				break
			}
			n.negate()
			next = n
		}
		prev, cur = cur, next
	}
	return seq, nil
}

type ptKind int

const (
	negInf ptKind = iota
	posInf
	ratPt
)

type pt struct {
	kind     ptKind
	num, den *big.Int // den > 0
}

func ratI(n, d int64) pt { return pt{ratPt, big.NewInt(n), big.NewInt(d)} }

func signAt(p spoly, x pt) (int, error) {
	d := p.degree()
	if d < 0 {
		d = 0
	}
	switch x.kind {
	case posInf:
		return p[d].Sign(), nil
	case negInf:
		if d%2 == 0 {
			return p[d].Sign(), nil
		}
		return -p[d].Sign(), nil
	case ratPt:
	}
	acc := new(big.Int).Set(p[d])
	qp := big.NewInt(1)
	for k := d - 1; k >= 0; k-- {
		var err error
		if qp, err = mulc(qp, x.den); err != nil {
			return 0, err
		}
		l, err := mulc(acc, x.num)
		if err != nil {
			return 0, err
		}
		r, err := mulc(p[k], qp)
		if err != nil {
			return 0, err
		}
		if acc, err = addc(l, r); err != nil {
			return 0, err
		}
	}
	return acc.Sign(), nil
}

func (s *sturmSeq) variations(x pt) (int, error) {
	last, v := 0, 0
	for _, p := range s.p {
		sg, err := signAt(p, x)
		if err != nil {
			return 0, err
		}
		if sg == 0 {
			continue
		}
		if last != 0 && sg != last {
			v++
		}
		last = sg
	}
	return v, nil
}

func (s *sturmSeq) countBetween(a, b pt) (int, error) {
	va, err := s.variations(a)
	if err != nil {
		return 0, err
	}
	vb, err := s.variations(b)
	if err != nil {
		return 0, err
	}
	if va < vb {
		return 0, nil
	}
	return va - vb, nil
}

func rat(num, den int64) (n, d *big.Int, err error) {
	if den == 0 {
		return nil, nil, bad("zero denominator")
	}
	n, d = big.NewInt(num), big.NewInt(den)
	if d.Sign() < 0 {
		n.Neg(n)
		d.Neg(d)
	}
	return n, d, nil
}

func trim(p spoly, n int) []*big.Int {
	out := make([]*big.Int, n)
	for i := range out {
		out[i] = new(big.Int).Set(p[i])
	}
	return out
}

// SquareFreePart gives the square-free part of c (c divided by the gcd of c and c') as primitive integer
// coefficients, constant term first, with the sign of the leading coefficient kept. The slice has len(c)
// entries. The second result is the degree of the part.
func SquareFreePart(c []int64) ([]*big.Int, int, error) {
	p, err := loadI64(c)
	if err != nil {
		return nil, 0, err
	}
	s, d, _, err := sqfree(p)
	if err != nil {
		return nil, 0, err
	}
	return trim(s, len(c)), d, nil
}

// HasMultipleRoot reports whether c has a repeated root.
func HasMultipleRoot(c []int64) (bool, error) {
	p, err := loadI64(c)
	if err != nil {
		return false, err
	}
	_, _, dg, err := sqfree(p)
	return dg >= 1, err
}

// SturmSequence gives the members of the Sturm sequence of the square-free part of c. Each member has
// 31 coefficients, constant term first, and unused entries are 0.
func SturmSequence(c []int64) ([][]*big.Int, error) {
	p, err := loadI64(c)
	if err != nil {
		return nil, err
	}
	seq, err := buildSeq(p)
	if err != nil {
		return nil, err
	}
	out := make([][]*big.Int, len(seq.p))
	for i, m := range seq.p {
		out[i] = trim(m, sturmLen)
	}
	return out, nil
}

func countAll(c spoly) (int, error) {
	seq, err := buildSeq(c)
	if err != nil {
		return 0, err
	}
	return seq.countBetween(pt{kind: negInf}, pt{kind: posInf})
}

// CountRealRoots counts the distinct real roots of the polynomial c (constant term first).
func CountRealRoots(c []int64) (int, error) {
	p, err := loadI64(c)
	if err != nil {
		return 0, err
	}
	return countAll(p)
}

func clearDenominators(num, den []int64) (spoly, int, error) {
	if len(num) != len(den) {
		return nil, 0, bad("numerator and denominator lengths differ")
	}
	if len(num) > sturmLen {
		return nil, 0, bad("degree above 30")
	}
	l := big.NewInt(1)
	for _, d := range den {
		if d == 0 {
			return nil, 0, bad("zero denominator")
		}
		ad := new(big.Int).Abs(big.NewInt(d))
		g := new(big.Int).GCD(nil, nil, l, ad)
		var err error
		if l, err = mulc(new(big.Int).Quo(l, g), ad); err != nil {
			return nil, 0, err
		}
	}
	out := newSPoly()
	for i := range num {
		f := new(big.Int).Quo(l, big.NewInt(den[i]))
		v, err := mulc(big.NewInt(num[i]), f)
		if err != nil {
			return nil, 0, err
		}
		out[i].Set(v)
	}
	return out, len(num), nil
}

func loadPoly(p spoly, n int) (spoly, error) { return sturmLoad(trim(p, n)) }

// CountRealRootsRational counts the distinct real roots of the polynomial with the coefficients num[i]/den[i].
func CountRealRootsRational(num, den []int64) (int, error) {
	v, n, err := clearDenominators(num, den)
	if err != nil {
		return 0, err
	}
	p, err := loadPoly(v, n)
	if err != nil {
		return 0, err
	}
	return countAll(p)
}

func countInSeq(c spoly, an, ad, bn, bd int64) (int, error) {
	a1, a2, err := rat(an, ad)
	if err != nil {
		return 0, err
	}
	b1, b2, err := rat(bn, bd)
	if err != nil {
		return 0, err
	}
	l, err := mulc(a1, b2)
	if err != nil {
		return 0, err
	}
	r, err := mulc(b1, a2)
	if err != nil {
		return 0, err
	}
	if l.Cmp(r) >= 0 {
		return 0, bad("a >= b")
	}
	seq, err := buildSeq(c)
	if err != nil {
		return 0, err
	}
	return seq.countBetween(pt{ratPt, a1, a2}, pt{ratPt, b1, b2})
}

// CountRealRootsIn counts the distinct real roots of c in (a, b], with a = aNum/aDen and b = bNum/bDen.
func CountRealRootsIn(c []int64, aNum, aDen, bNum, bDen int64) (int, error) {
	p, err := loadI64(c)
	if err != nil {
		return 0, err
	}
	return countInSeq(p, aNum, aDen, bNum, bDen)
}

// CountRealRootsInRational is CountRealRootsIn for the coefficients num[i]/den[i].
func CountRealRootsInRational(num, den []int64, aNum, aDen, bNum, bDen int64) (int, error) {
	v, n, err := clearDenominators(num, den)
	if err != nil {
		return 0, err
	}
	p, err := loadPoly(v, n)
	if err != nil {
		return 0, err
	}
	return countInSeq(p, aNum, aDen, bNum, bDen)
}

// CountPositiveRoots counts the distinct roots of c that are greater than 0.
func CountPositiveRoots(c []int64) (int, error) {
	p, err := loadI64(c)
	if err != nil {
		return 0, err
	}
	seq, err := buildSeq(p)
	if err != nil {
		return 0, err
	}
	return seq.countBetween(ratI(0, 1), pt{kind: posInf})
}

// CountNegativeRoots counts the distinct roots of c that are less than 0.
func CountNegativeRoots(c []int64) (int, error) {
	p, err := loadI64(c)
	if err != nil {
		return 0, err
	}
	seq, err := buildSeq(p)
	if err != nil {
		return 0, err
	}
	upto, err := seq.countBetween(pt{kind: negInf}, ratI(0, 1))
	if err != nil {
		return 0, err
	}
	if seq.p[0][0].Sign() == 0 {
		upto--
	}
	return upto, nil
}

// SignChanges counts the sign changes of the coefficients of c, zeros skipped (Descartes' rule).
func SignChanges(c []int64) int {
	last, n := 0, 0
	for _, x := range c {
		s := 0
		if x > 0 {
			s = 1
		} else if x < 0 {
			s = -1
		}
		if s == 0 {
			continue
		}
		if last != 0 && s != last {
			n++
		}
		last = s
	}
	return n
}

// RootBound gives B with |x| < B for every root x of c (the Cauchy bound, 1 + max |c_k / c_n|).
func RootBound(c []int64) (float64, error) {
	p, err := loadI64(c)
	if err != nil {
		return 0, err
	}
	d := p.degree()
	lead := toF64(new(big.Int).Abs(p[d]))
	m := 0.0
	for _, x := range p[:d] {
		if r := toF64(new(big.Int).Abs(x)) / lead; r > m {
			m = r
		}
	}
	return 1 + m, nil
}

func dyadic(p *big.Int, s uint) float64 {
	return toF64(p) / math.Float64frombits((1023+uint64(s))<<52)
}

type iso struct {
	seq *sturmSeq
	out []Interval
}

func isoPoint(p *big.Int, s uint) (pt, error) {
	if s > 100 {
		return pt{}, &OverflowError{}
	}
	return pt{ratPt, p, new(big.Int).Lsh(big.NewInt(1), s)}, nil
}

func (it *iso) run(lo, hi *big.Int, s uint, k int) error {
	if k == 0 {
		return nil
	}
	if k == 1 {
		pnt, err := isoPoint(hi, s)
		if err != nil {
			return err
		}
		sg, err := signAt(it.seq.p[0], pnt)
		if err != nil {
			return err
		}
		h := dyadic(hi, s)
		if sg == 0 {
			it.out = append(it.out, Interval{h, h})
		} else {
			it.out = append(it.out, Interval{dyadic(lo, s), h})
		}
		return nil
	}
	two := big.NewInt(2)
	lo2, err := mulc(lo, two)
	if err != nil {
		return err
	}
	hi2, err := mulc(hi, two)
	if err != nil {
		return err
	}
	mid, err := addc(lo, hi)
	if err != nil {
		return err
	}
	a, err := isoPoint(lo2, s+1)
	if err != nil {
		return err
	}
	b, err := isoPoint(mid, s+1)
	if err != nil {
		return err
	}
	left, err := it.seq.countBetween(a, b)
	if err != nil {
		return err
	}
	if err := it.run(lo2, mid, s+1, left); err != nil {
		return err
	}
	rest := k - left
	if rest < 0 {
		rest = 0
	}
	return it.run(mid, hi2, s+1, rest)
}

// IsolateRealRoots gives one interval (lo, hi] for each distinct real root of c, in increasing order.
// The ends are dyadic numbers. A root exactly at the end x is the point interval (x, x).
func IsolateRealRoots(c []int64) ([]Interval, error) {
	p, err := loadI64(c)
	if err != nil {
		return nil, err
	}
	bound, err := RootBound(c)
	if err != nil {
		return nil, err
	}
	if bound >= 1e30 {
		return nil, &OverflowError{}
	}
	seq, err := buildSeq(p)
	if err != nil {
		return nil, err
	}
	b := big.NewInt(1)
	for toF64(b) <= bound {
		b.Lsh(b, 1)
	}
	total, err := seq.countBetween(pt{kind: negInf}, pt{kind: posInf})
	if err != nil {
		return nil, err
	}
	it := &iso{seq: seq}
	if err := it.run(new(big.Int).Neg(b), b, 0, total); err != nil {
		return nil, err
	}
	return it.out, nil
}

func sturmHorner(c []float64, x float64) float64 {
	acc := 0.0
	for i := len(c) - 1; i >= 0; i-- {
		acc = acc*x + c[i]
	}
	return acc
}

func isZero(x float64) bool { return math.Float64bits(x)<<1 == 0 }

// RefineRealRoots refines each interval of IsolateRealRoots to a root of c. The tolerance is the absolute
// tolerance of x (0 or more); the relative tolerance is 2 machine epsilons.
func RefineRealRoots(c []int64, intervals []Interval, tolerance float64) ([]RefinedRoot, error) {
	p, err := loadI64(c)
	if err != nil {
		return nil, err
	}
	if math.IsNaN(tolerance) || tolerance < 0 {
		return nil, bad("tolerance is NaN or negative")
	}
	s, d, _, err := sqfree(p)
	if err != nil {
		return nil, err
	}
	f := make([]float64, d+1)
	for i := range f {
		f[i] = toF64(s[i])
	}
	opts := Options[float64]{Xtol: tolerance, Rtol: 2 * 0x1p-52, MaxIter: 200}
	out := make([]RefinedRoot, 0, len(intervals))
	for _, iv := range intervals {
		r, err := refineOne(f, iv, opts)
		if err != nil {
			return nil, err
		}
		out = append(out, r)
	}
	return out, nil
}

// bisectZeroLo handles an interval whose low end is an exact root of f.
func bisectZeroLo(f []float64, lo, hi, fhi float64) (float64, bool) {
	for range 200 {
		m := lo/2 + hi/2
		fm := sturmHorner(f, m)
		if isZero(fm) {
			return m, true
		}
		if (fm < 0) != (fhi < 0) {
			return 0, false
		}
		hi, fhi = m, fm
	}
	return 0, false
}

func refineOne(f []float64, iv Interval, opts Options[float64]) (RefinedRoot, error) {
	lo, hi := iv.Lo, iv.Hi
	if math.IsNaN(lo) || math.IsNaN(hi) || lo > hi {
		return RefinedRoot{}, bad("interval with lo > hi")
	}
	fhi := sturmHorner(f, hi)
	if isZero(hi-lo) || isZero(fhi) {
		return RefinedRoot{hi, 0}, nil
	}
	if isZero(sturmHorner(f, lo)) {
		if m, ok := bisectZeroLo(f, lo, hi, fhi); ok {
			return RefinedRoot{m, 0}, nil
		}
		// Not found: the original loop narrowed lo before Brent.
		lo = narrowLo(f, lo, hi, fhi)
	}
	r, err := Brent(func(x float64) float64 { return sturmHorner(f, x) }, lo, hi, opts)
	var il *IterationLimitError[float64]
	switch {
	case err == nil:
		return RefinedRoot{r.Root, r.Bracket[1] - r.Bracket[0]}, nil
	case errors.As(err, &il):
		return RefinedRoot{il.Best, il.Bracket[1] - il.Bracket[0]}, nil
	case errors.Is(err, ErrNoSignChange):
		return RefinedRoot{}, bad("interval has no sign change")
	default:
		return RefinedRoot{}, bad("refinement failed")
	}
}

// narrowLo replays the bisection of bisectZeroLo and returns the lo it ends with.
func narrowLo(f []float64, lo, hi, fhi float64) float64 {
	for range 200 {
		m := lo/2 + hi/2
		fm := sturmHorner(f, m)
		if isZero(fm) {
			return lo
		}
		if (fm < 0) != (fhi < 0) {
			return m
		}
		hi, fhi = m, fm
	}
	return lo
}

// RealRoots isolates and refines every distinct real root of c, in increasing order.
func RealRoots(c []int64) ([]RefinedRoot, error) {
	iv, err := IsolateRealRoots(c)
	if err != nil {
		return nil, err
	}
	return RefineRealRoots(c, iv, 0)
}
