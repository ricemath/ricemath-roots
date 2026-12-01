package roots

import (
	"errors"
	"math"
	"testing"
)

func bracketingReplay[T Float](t *testing.T, solver func(func(T) T, T, T, Options[T]) (Root[T], error), itp bool, want int, total uint64) {
	t.Helper()
	r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		root, err := solver(p.f, c.a, c.b, o)
		return root, true, err
	}, func(c caseT[T]) uint32 {
		if itp {
			return bisectionBound(c) + 1
		}
		return 3 * bisectionBound(c)
	})
	if r.rows != want || r.skipped != 0 || r.evaluations >= total {
		t.Fatalf("report %+v", r)
	}
	t.Logf("%+v; bisection total %d", r, total)
}
func TestITPReplayF64(t *testing.T) { bracketingReplay(t, ITP[float64], true, 204, 9492) }
func TestITPReplayF32(t *testing.T) { bracketingReplay(t, ITP[float32], true, 193, 6156) }

func bracketingErrors(t *testing.T, solver func(func(float64) float64, float64, float64, Options[float64]) (Root[float64], error)) {
	t.Helper()
	o := DefaultOptions[float64]()
	_, err := solver(func(x float64) float64 { return float64(x*x) + 1 }, -1, 1, o)
	wantNoSignChange(t, err, -1.0, 1.0, 2.0, 2.0)
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		_, err = solver(func(float64) float64 { return bad }, 0, 1, o)
		wantNonFinite(t, err, 0, bad)
		_, err = solver(func(x float64) float64 { return x }, bad, 1, o)
		wantInvalid(t, err)
	}
	_, err = solver(func(x float64) float64 { return 1 / x }, -1, 1, o)
	wantNonFinite(t, err, 0, math.Inf(1))
	invalid := o
	invalid.Xtol = -1
	_, err = solver(func(x float64) float64 { return x }, 0, 1, invalid)
	wantInvalid(t, err)
	o.MaxIter = 1
	var calls uint32
	_, err = solver(func(x float64) float64 { calls++; return float64(x*x) - 2 }, 0, 2, o)
	got := limitOf[float64](t, err)
	if got.Iterations != 1 || got.Evaluations != calls || calls != 3 || got.Best < got.Bracket[0] || got.Best > got.Bracket[1] || got.Bracket[0]*got.Bracket[0] >= 2 || got.Bracket[1]*got.Bracket[1] <= 2 {
		t.Fatalf("%+v; calls %d", got, calls)
	}
}
func TestITPErrors(t *testing.T) { bracketingErrors(t, ITP[float64]) }
func TestITPReversedBracketAndExactZeros(t *testing.T) {
	r, err := ITP(func(x float32) float32 { return float32(x*x) - 2 }, 2, 0, DefaultOptions[float32]())
	if err != nil || fabs(r.Root-float32(math.Sqrt2)) > DefaultOptions[float32]().Tolerance(r.Root) {
		t.Fatal(r, err)
	}
	for _, c := range [][3]float64{{1, 5, 1}, {0, 1, 2}, {0, 2, 3}} {
		root, e := ITP(func(x float64) float64 { return x - 1 }, c[0], c[1], DefaultOptions[float64]())
		if e != nil || root.Root != 1 || root.Value != 0 || root.Stop != StopExactZero || root.Evaluations != uint32(c[2]) {
			t.Fatal(root, e)
		}
	}
}

func TestITPExtremeDefaultLimit(t *testing.T) {
	_, err := ITP(func(x float64) float64 { return x - 1 }, -math.MaxFloat64, math.MaxFloat64, DefaultOptions[float64]())
	if !errors.Is(err, ErrIterationLimit) {
		t.Fatal(err)
	}
}
