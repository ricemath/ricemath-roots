package roots

import (
	"math"
	"testing"
)

func brentReplay[T Float](t *testing.T, want int, total uint64) {
	t.Helper()
	r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		r, e := Brent(p.f, c.a, c.b, o)
		return r, true, e
	}, func(c caseT[T]) uint32 { return 3 * bisectionBound(c) })
	if r.rows != want || r.skipped != 0 || r.evaluations >= total {
		t.Fatalf("report %+v", r)
	}
	t.Logf("%+v; bisection total %d", r, total)
}
func TestBrentReplayF64(t *testing.T) { brentReplay[float64](t, 204, 9492) }
func TestBrentReplayF32(t *testing.T) { brentReplay[float32](t, 193, 6156) }
func TestBrentRejectsInvalidInputsBeforeEvaluation(t *testing.T) {
	o := DefaultOptions[float64]()
	f := func(float64) float64 { t.Fatal("invalid input evaluated"); return 0 }
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, e := Brent(f, x, 1, o)
		if _, ok := e.(*InvalidInputError); !ok {
			t.Fatalf("%v", e)
		}
	}
	for i := 0; i < 3; i++ {
		bad := o
		switch i {
		case 0:
			bad.Xtol = -1
		case 1:
			bad.Rtol = math.NaN()
		case 2:
			bad.MaxIter = 0
		}
		_, e := Brent(f, 0, 1, bad)
		if _, ok := e.(*InvalidInputError); !ok {
			t.Fatalf("%v", e)
		}
	}
}
func TestBrentReportsSignAndNonfiniteErrors(t *testing.T) {
	o := DefaultOptions[float64]()
	_, e := Brent(func(x float64) float64 { return float64(x*x) + 1 }, 1, -1, o)
	if v, ok := e.(*NoSignChangeError[float64]); !ok || v.Lo != -1 || v.Hi != 1 {
		t.Fatalf("%v", e)
	}
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, interior := range []bool{false, true} {
			_, e := Brent(func(x float64) float64 {
				if interior && (x == -1 || x == 1) {
					return x
				}
				return v
			}, -1, 1, o)
			want := -1.0
			if interior {
				want = 0
			}
			if r, ok := e.(*NonFiniteValueError[float64]); !ok || r.X != want || !(math.IsNaN(v) && math.IsNaN(r.Value) || r.Value == v) {
				t.Fatalf("%v", e)
			}
		}
	}
}
func TestBrentReportsIterationLimitWithCountsAndBracket(t *testing.T) {
	o := DefaultOptions[float64]()
	o.MaxIter = 1
	_, e := Brent(func(x float64) float64 { return float64(x*x) - 2 }, 0, 2, o)
	r, ok := e.(*IterationLimitError[float64])
	if !ok {
		t.Fatalf("%v", e)
	}
	lo, hi := r.Bracket[0], r.Bracket[1]
	if r.Iterations != 1 || r.Evaluations != 3 || !(lo <= r.Best && r.Best <= hi) || (lo*lo-2)*(hi*hi-2) >= 0 {
		t.Fatalf("%+v", r)
	}
}
func TestBrentHandlesReversedBracketsAndExactZeros(t *testing.T) {
	for _, c := range [][3]float64{{1, 5, 1}, {-2, 1, 2}, {5, 1, 1}, {0, 2, 3}} {
		r, e := Brent(func(x float64) float64 { return x - 1 }, c[0], c[1], DefaultOptions[float64]())
		if e != nil || r.Root != 1 || r.Value != 0 || r.Stop != StopExactZero || r.Evaluations != uint32(c[2]) {
			t.Fatalf("%+v %v", r, e)
		}
	}
	r, e := Brent(func(x float32) float32 { return float32(x*x) - 2 }, 2, 0, DefaultOptions[float32]())
	if e != nil || fabs(r.Root-float32(math.Sqrt2)) > 4*epsilon[float32]() {
		t.Fatalf("%+v %v", r, e)
	}
}
func TestBrentZeroTolerancesStopAtAdjacentFloats(t *testing.T) {
	o := Options[float64]{MaxIter: 2000}
	r, e := Brent(func(x float64) float64 { return float64(x*x) - 2 }, 1, 2, o)
	if e != nil || r.Stop != StopNoProgress || r.Bracket[1] != nextUp(r.Bracket[0]) || r.Evaluations != r.Iterations+2 {
		t.Fatalf("%+v %v", r, e)
	}
}
func TestBrentHandlesExtremeBracketsAndSubnormalSpacing(t *testing.T) {
	r, e := Brent(func(x float64) float64 { return x/math.MaxFloat64 - 0.25 }, -math.MaxFloat64, math.MaxFloat64, DefaultOptions[float64]())
	if e != nil || !isFinite(r.Root) || fabs(r.Root/math.MaxFloat64-0.25) > epsilon[float64]() || r.Value != r.Root/math.MaxFloat64-0.25 {
		t.Fatalf("%+v %v", r, e)
	}
	tiny := math.Float64frombits(1)
	r, e = Brent(func(x float64) float64 {
		if x == 0 {
			return -1
		}
		return 1
	}, 0, 2*tiny, Options[float64]{MaxIter: 100})
	if e != nil || r.Stop != StopNoProgress || r.Bracket != [2]float64{0, tiny} || r.Iterations != 1 || r.Evaluations != 3 {
		t.Fatalf("%+v %v", r, e)
	}
}
