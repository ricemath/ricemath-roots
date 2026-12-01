package roots

import (
	"math"
	"testing"
)

func chandrupatlaReplay[T Float](t *testing.T, want int, total uint64) {
	t.Helper()
	r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		root, err := Chandrupatla(p.f, c.a, c.b, o)
		return root, true, err
	}, func(c caseT[T]) uint32 { return 3 * bisectionBound(c) })
	if r.rows != want || r.skipped != 0 || r.evaluations >= total {
		t.Fatalf("report %+v", r)
	}
	t.Logf("%+v; bisection total %d", r, total)
}

func TestChandrupatlaReplayF64(t *testing.T) { chandrupatlaReplay[float64](t, 204, 9492) }
func TestChandrupatlaReplayF32(t *testing.T) { chandrupatlaReplay[float32](t, 193, 6156) }

func TestChandrupatlaReportsEachError(t *testing.T) {
	o := DefaultOptions[float64]()
	_, err := Chandrupatla(func(x float64) float64 { return float64(x*x) + 1 }, -1, 1, o)
	wantNoSignChange(t, err, -1.0, 1.0, 2.0, 2.0)
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		_, err = Chandrupatla(func(float64) float64 { return bad }, -1, 1, o)
		wantNonFinite(t, err, -1.0, bad)
	}
	_, err = Chandrupatla(func(x float64) float64 { return 1 / x }, -1, 1, o)
	wantNonFinite(t, err, 0, math.Inf(1))
	_, err = Chandrupatla(func(x float64) float64 { return x }, math.NaN(), 1, o)
	wantInvalid(t, err)
	invalid := o
	invalid.Xtol = -1
	_, err = Chandrupatla(func(x float64) float64 { return x }, -1, 1, invalid)
	wantInvalid(t, err)
	short := o
	short.MaxIter = 1
	_, err = Chandrupatla(func(x float64) float64 { return float64(x*x) - 2 }, 0, 2, short)
	got := limitOf[float64](t, err)
	if got.Iterations != 1 || got.Evaluations != 3 || got.Best != 1 || got.Bracket != [2]float64{1, 2} {
		t.Fatalf("%+v", got)
	}
}

func TestChandrupatlaZeroTolerancesReachNeighboringFloats(t *testing.T) {
	r, err := Chandrupatla(func(x float64) float64 { return float64(x*x) - 2 }, 1, 2, Options[float64]{MaxIter: 2000})
	wantAdjacent(t, r, err)
}
