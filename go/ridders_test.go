package roots

import (
	"errors"
	"math"
	"testing"
)

func riddersReplay[T Float](t *testing.T, want int, total uint64) {
	t.Helper()
	r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		root, err := Ridders(p.f, c.a, c.b, o)
		return root, true, err
	}, func(c caseT[T]) uint32 { return 2 * bisectionBound(c) })
	if r.rows != want || r.skipped != 0 || r.evaluations >= total {
		t.Fatalf("report %+v", r)
	}
	t.Logf("%+v; bisection total %d", r, total)
}

func TestRiddersReplayF64(t *testing.T) { riddersReplay[float64](t, 204, 9492) }
func TestRiddersReplayF32(t *testing.T) { riddersReplay[float32](t, 193, 6156) }

func TestRiddersExactZerosAndReversedBracket(t *testing.T) {
	o := DefaultOptions[float64]()
	r, err := Ridders(func(x float64) float64 { return x - 1 }, 5, 1, o)
	wantExact(t, r, err, 1, 1)
	r, err = Ridders(func(x float64) float64 { return x - 2 }, 0, 4, o)
	wantExact(t, r, err, 2, 3)
	r32, err32 := Ridders(func(x float32) float32 { return float32(x*x) - 2 }, 2, 0, DefaultOptions[float32]())
	if err32 != nil || fabs(r32.Root-float32(math.Sqrt2)) > 4*epsilon[float32]() {
		t.Fatalf("%+v %v", r32, err32)
	}
}

func TestRiddersErrorsAndEvaluationAccounting(t *testing.T) {
	o := DefaultOptions[float64]()
	_, err := Ridders(func(x float64) float64 { return float64(x*x) + 1 }, -1, 1, o)
	wantNoSignChange(t, err, -1.0, 1.0, 2.0, 2.0)
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		_, err = Ridders(func(float64) float64 { return bad }, -1, 1, o)
		wantNonFinite(t, err, -1.0, bad)
	}
	_, err = Ridders(func(x float64) float64 { return 1 / (x - 0.5) }, -1, 2, o)
	wantNonFinite(t, err, 0.5, math.Inf(1))
	_, err = Ridders(func(x float64) float64 { return x }, math.NaN(), 1, o)
	wantInvalid(t, err)
	invalid := o
	invalid.MaxIter = 0
	_, err = Ridders(func(x float64) float64 { return x }, -1, 1, invalid)
	wantInvalid(t, err)
	short := o
	short.MaxIter = 1
	calls := 0
	_, err = Ridders(func(x float64) float64 {
		calls++
		return float64(x*x) - 2
	}, 0, 2, short)
	got := limitOf[float64](t, err)
	lo, hi := got.Bracket[0], got.Bracket[1]
	if got.Iterations != 1 || got.Evaluations != uint32(calls) || got.Evaluations != 4 || lo > got.Best || got.Best > hi || !oppositeSigns(float64(lo*lo)-2, float64(hi*hi)-2) {
		t.Fatalf("%+v calls %d", got, calls)
	}
}

func TestRiddersZeroTolerancesReachNeighboringFloats(t *testing.T) {
	r, err := Ridders(func(x float64) float64 { return float64(x*x) - 2 }, 1, 2, Options[float64]{MaxIter: 2000})
	wantAdjacent(t, r, err)
}

func wantNoSignChange[T Float](t *testing.T, err error, lo, hi, flo, fhi T) {
	t.Helper()
	var got *NoSignChangeError[T]
	if errors.Is(err, ErrNoSignChange) && errors.As(err, &got) && got.Lo == lo && got.Hi == hi && got.FLo == flo && got.FHi == fhi {
		return
	}
	t.Fatalf("%v %+v", err, got)
}

func wantNonFinite[T Float](t *testing.T, err error, x, value T) {
	t.Helper()
	var got *NonFiniteValueError[T]
	ok := errors.Is(err, ErrNonFiniteValue) && errors.As(err, &got) && got.X == x && sameFloat(got.Value, value)
	if !ok {
		t.Fatalf("%v %+v", err, got)
	}
}

func sameFloat[T Float](a, b T) bool {
	if math.IsNaN(float64(a)) && math.IsNaN(float64(b)) {
		return true
	}
	return a == b
}

func wantInvalid(t *testing.T, err error) {
	t.Helper()
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
}

func limitOf[T Float](t *testing.T, err error) *IterationLimitError[T] {
	t.Helper()
	var got *IterationLimitError[T]
	if !errors.Is(err, ErrIterationLimit) || !errors.As(err, &got) {
		t.Fatalf("%v", err)
	}
	return got
}

func wantExact[T Float](t *testing.T, r Root[T], err error, root T, evals uint32) {
	t.Helper()
	if err != nil || r.Root != root || r.Stop != StopExactZero || r.Evaluations != evals {
		t.Fatalf("%+v %v", r, err)
	}
}

func wantAdjacent[T Float](t *testing.T, r Root[T], err error) {
	t.Helper()
	if err != nil || r.Stop != StopNoProgress || r.Bracket[1] != nextUp(r.Bracket[0]) {
		t.Fatalf("%+v %v", r, err)
	}
}
