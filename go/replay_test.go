package roots

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-roots-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-roots-rust/go/internal/fixture"
)

type row struct {
	id                    string
	problem               catalog.Problem
	a, b, root, halfwidth float64
	x0, brentq, toms748   *float64
}
type (
	caseT[T Float] struct {
		row  *row
		a, b T
		x0   *T
	}
	probe[T Float] struct {
		problem catalog.Problem
		calls   uint32
	}
)

func (p *probe[T]) value(x T) T { return T(p.problem.F(float64(x))) }
func (p *probe[T]) f(x T) T     { p.calls++; return p.value(x) }
func (p *probe[T]) d1(x T) (T, T) {
	d, ok := p.problem.D1(float64(x))
	if !ok {
		panic("family has no derivatives")
	}
	return p.f(x), T(d)
}

func (p *probe[T]) d2(x T) (T, T, T) {
	d, ok := p.problem.D2(float64(x))
	if !ok {
		panic("family has no derivatives")
	}
	f, d1 := p.d1(x)
	return f, d1, T(d)
}

type report struct {
	rows, skipped int
	evaluations   uint64
}

func readRows(t *testing.T, single bool) []row {
	t.Helper()
	name := "problems.tsv"
	if single {
		name = "problems_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(table.Columns, "\t") != "id\tfamily\tparams\ta\tb\tx0\troot\troot_dec\tx_brentq\tx_toms748\thalfwidth" {
		t.Fatal("unexpected fixture columns")
	}
	rows := make([]row, 0, len(table.Rows))
	for _, fields := range table.Rows {
		number := func(i int) *float64 {
			v, ok, e := fixture.Float(fields[i])
			if e != nil {
				t.Fatalf("%s: %v", fields[0], e)
			}
			if !ok {
				return nil
			}
			return &v
		}
		params, e := fixture.Floats(fields[2])
		if e != nil {
			t.Fatalf("%s: %v", fields[0], e)
		}
		rows = append(rows, row{fields[0], catalog.Problem{Family: fields[1], Params: params}, *number(3), *number(4), *number(6), *number(10), number(5), number(8), number(9)})
	}
	return rows
}

func bisectionBound[T Float](c caseT[T]) uint32 {
	return 2 + uint32(math.Max(0, math.Ceil(math.Log2(math.Abs(float64(c.b)-float64(c.a))/float64(DefaultOptions[T]().Xtol)))))
}

func check[T Float](c caseT[T], o Options[T], r Root[T]) string {
	x, lo, hi := r.Root, r.Bracket[0], r.Bracket[1]
	p := probe[T]{problem: c.row.problem}
	if !isFinite(x) || !isFinite(lo) || !isFinite(hi) || lo > x || x > hi {
		return "P: root not inside finite bracket"
	}
	fx := p.value(x)
	if math.Float64bits(float64(r.Value)) != math.Float64bits(float64(fx)) {
		return "P: value differs from f(root)"
	}
	flo, fhi := p.value(lo), p.value(hi)
	sign := flo == 0 || fhi == 0 || oppositeSigns(flo, fhi)
	if msg := checkStop(r, o, fx, sign); msg != "" {
		return msg
	}
	w := float64(hi) - float64(lo)
	if r.Stop == StopExactZero {
		w = 0
	}
	h := c.row.halfwidth
	s := 2 * math.Max(math.Abs(c.row.root)*float64(epsilon[T]()), float64(minPositive[T]())*float64(epsilon[T]()))
	if math.Abs(float64(x)-c.row.root) > w+h+s {
		return "O: oracle distance"
	}
	for _, y := range []*float64{c.row.brentq, c.row.toms748} {
		if y != nil && math.Abs(float64(x)-*y) > w+2*h+float64(8*0x1p-52*math.Abs(*y))+s {
			return "X: scipy distance"
		}
	}
	return ""
}

func checkStop[T Float](r Root[T], o Options[T], fx T, sign bool) string {
	lo, hi := r.Bracket[0], r.Bracket[1]
	switch {
	case r.Stop == StopExactZero && fx == 0, r.Stop == StopTolerance && sign && o.Converged(lo, hi, r.Root), r.Stop == StopNoProgress && sign && (hi == lo || hi == nextUp(lo)):
		return ""
	default:
		return "P: stop rule"
	}
}

func replay[T Float](t *testing.T, solver func(caseT[T], *probe[T], Options[T]) (Root[T], bool, error), bound func(caseT[T]) uint32) report {
	t.Helper()
	var result report
	var failures []string
	o := DefaultOptions[T]()
	for _, r := range readRows(t, is32[T]()) {
		if !catalog.Known(r.problem.Family) {
			failures = append(failures, r.id+": unknown family "+r.problem.Family)
			continue
		}
		c := caseT[T]{row: &r, a: T(r.a), b: T(r.b)}
		if r.x0 != nil {
			x := T(*r.x0)
			c.x0 = &x
		}
		p := probe[T]{problem: r.problem}
		root, run, err := solver(c, &p, o)
		if !run {
			result.skipped++
			continue
		}
		result.rows++
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: solver error: %v", r.id, err))
			continue
		}
		msg := check(c, o, root)
		for _, rule := range []struct {
			bad     bool
			message string
		}{
			{root.Iterations > o.MaxIter, " iterations exceed MaxIter"},
			{root.Evaluations != p.calls, " evaluations differ from counted calls"},
			{root.Evaluations > bound(c), " evaluations exceed bound"},
		} {
			if rule.bad {
				msg += rule.message
			}
		}
		if msg != "" {
			failures = append(failures, r.id+": "+msg)
		}
		result.evaluations += uint64(root.Evaluations)
	}
	if result.rows == 0 {
		failures = append(failures, "every row skipped")
	}
	if len(failures) > 0 {
		t.Errorf("replay failures:\n%s", strings.Join(failures, "\n"))
	}
	return result
}

func bisectReplay[T Float](t *testing.T, want int) report {
	t.Helper()
	r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		r, e := Bisect(p.f, c.a, c.b, o)
		return r, true, e
	}, bisectionBound[T])
	if r.rows != want || r.skipped != 0 {
		t.Errorf("report %+v, want %d rows", r, want)
	}
	return r
}
func TestBisectReplayF64(t *testing.T) { t.Logf("%+v", bisectReplay[float64](t, 204)) }
func TestBisectReplayF32(t *testing.T) { t.Logf("%+v", bisectReplay[float32](t, 193)) }
func TestCatalogValuesAtBracketEnds(t *testing.T) {
	for _, r := range readRows(t, false) {
		if !catalog.Known(r.problem.Family) || !(r.problem.F(r.a)*r.problem.F(r.b) <= 0) {
			t.Errorf("%s: unknown family or no sign change", r.id)
		}
		if r.x0 != nil && !(r.a <= *r.x0 && *r.x0 <= r.b) {
			t.Errorf("%s: x0 outside bracket", r.id)
		}
	}
}

func TestCatalogDerivatives(t *testing.T) {
	checked := 0
	for _, r := range readRows(t, false) {
		for _, fraction := range []float64{0.3, 0.5, 0.7} {
			x := r.a + float64(fraction*(r.b-r.a))
			h := 1e-6 * math.Max(math.Abs(x), 1)
			_, ok := r.problem.D1(x)
			if !ok {
				continue
			}
			p := probe[float64]{problem: r.problem}
			_, d1, d2 := p.d2(x)
			if p.calls != 1 {
				t.Fatal("derivative probe count")
			}
			plus, _ := r.problem.D1(x + h)
			minus, _ := r.problem.D1(x - h)
			for i, pair := range [][2]float64{{(r.problem.F(x+h) - r.problem.F(x-h)) / (2 * h), d1}, {(plus - minus) / (2 * h), d2}} {
				if !(math.Abs(pair[0]-pair[1]) <= 1e-5*math.Max(math.Abs(pair[1]), 1)) {
					t.Errorf("%s at %g: derivative %d = %g, difference %g", r.id, x, i+1, pair[1], pair[0])
				}
			}
			checked++
		}
	}
	if checked <= 400 {
		t.Errorf("only %d derivative checks", checked)
	}
}
