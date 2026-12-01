package roots

import (
	"errors"
	"math"
	"testing"
)

func derivativeReplay[T Float](t *testing.T, halley bool, want int, total uint64) {
	t.Helper()
	run := func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		if _, ok := c.row.problem.D1(float64(c.a)); !ok || c.x0 == nil {
			return Root[T]{}, false, nil
		}
		if halley {
			r, e := Halley(p.d2, c.a, c.b, *c.x0, o)
			return r, true, e
		}
		r, e := Newton(p.d1, c.a, c.b, *c.x0, o)
		return r, true, e
	}
	r := replay(t, run, func(c caseT[T]) uint32 { return 2*bisectionBound(c) + 1 })
	baseline := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		if _, ok := c.row.problem.D1(float64(c.a)); !ok || c.x0 == nil {
			return Root[T]{}, false, nil
		}
		r, e := Bisect(p.f, c.a, c.b, o)
		return r, true, e
	}, bisectionBound[T])
	if r.rows != want || baseline.rows != want || r.evaluations >= baseline.evaluations || r.evaluations >= total {
		t.Fatalf("report %+v; baseline %+v", r, baseline)
	}
	t.Logf("report %+v; baseline %+v", r, baseline)
}
func TestNewtonReplayF64(t *testing.T) { derivativeReplay[float64](t, false, 157, 9492) }
func TestNewtonReplayF32(t *testing.T) { derivativeReplay[float32](t, false, 147, 6156) }
func TestHalleyReplayF64(t *testing.T) { derivativeReplay[float64](t, true, 157, 9492) }
func TestHalleyReplayF32(t *testing.T) { derivativeReplay[float32](t, true, 147, 6156) }

type derivativeSolver = func(func(float64) (float64, float64, float64), float64, float64, float64, Options[float64]) (Root[float64], error)

func derivativeSolvers(t *testing.T, test func(*testing.T, derivativeSolver)) {
	t.Helper()
	t.Run("Newton", func(t *testing.T) {
		test(t, func(f func(float64) (float64, float64, float64), a, b, x float64, o Options[float64]) (Root[float64], error) {
			return Newton(func(x float64) (float64, float64) { v, d, _ := f(x); return v, d }, a, b, x, o)
		})
	})
	t.Run("Halley", func(t *testing.T) { test(t, Halley[float64]) })
}
func TestNewtonHalleyErrors(t *testing.T) {
	derivativeSolvers(t, func(t *testing.T, run derivativeSolver) {
		o := DefaultOptions[float64]()
		_, e := run(func(x float64) (float64, float64, float64) { return float64(x*x) + 1, 2 * x, 2 }, -1, 1, 0, o)
		wantNoSignChange(t, e, -1.0, 1.0, 2.0, 2.0)
		f := func(x float64) (float64, float64, float64) { return x, 1, 0 }
		for _, bad := range []float64{math.NaN(), math.Inf(1)} {
			_, e = run(func(float64) (float64, float64, float64) { return bad, 1, 0 }, -1, 1, 0, o)
			wantNonFinite(t, e, -1, bad)
			_, e = run(f, bad, 1, 0, o)
			wantInvalid(t, e)
		}
		for _, x := range []float64{-2, 2, math.NaN(), math.Inf(1)} {
			_, e = run(f, -1, 1, x, o)
			wantInvalid(t, e)
		}
		bad := o
		bad.Xtol = -1
		_, e = run(f, -1, 1, 0, bad)
		wantInvalid(t, e)
		o.MaxIter = 1
		_, e = run(func(x float64) (float64, float64, float64) { return float64(x*x) - 2, 2 * x, 2 }, 0, 2, 1, o)
		limit := limitOf[float64](t, e)
		if limit.Iterations != 1 || limit.Evaluations != 3 {
			t.Fatal(limit)
		}
		_, e = run(func(x float64) (float64, float64, float64) {
			if x == 0.5 {
				return math.NaN(), 1, 0
			}
			return x, 1, 0
		}, -1, 1, 0.5, o)
		wantNonFinite(t, e, 0.5, math.NaN())
	})
}
func TestNewtonHalleyBisectsAfterTwoStepsWithoutHalving(t *testing.T) {
	derivativeSolvers(t, func(t *testing.T, run derivativeSolver) {
		o := DefaultOptions[float64]()
		o.MaxIter = 3
		var calls []float64
		_, e := run(func(x float64) (float64, float64, float64) {
			calls = append(calls, x)
			fx := x - 0.9
			return fx, -100 * fx, 0
		}, 0, 1, 0.1, o)
		if !errors.Is(e, ErrIterationLimit) || len(calls) != 5 {
			t.Fatal(calls, e)
		}
		if math.Abs(calls[3]-0.11) >= 0x1p-52 || calls[4] != midpoint(calls[3], 1) {
			t.Fatal(calls)
		}
	})
}
func TestNewtonHalleySafeguardsAndEndpoints(t *testing.T) {
	derivativeSolvers(t, func(t *testing.T, run derivativeSolver) {
		o := DefaultOptions[float64]()
		for _, d := range []float64{0, math.NaN(), math.Inf(1), 1e-300, -1} {
			r, e := run(func(x float64) (float64, float64, float64) { return float64(x*x) - 2, d, 0 }, 2, 0, 1.5, o)
			if e != nil || math.Abs(r.Root-math.Sqrt2) >= 1e-11 {
				t.Fatal(r, e)
			}
		}
		for _, c := range [][4]float64{{1, 3, 2, 1}, {0, 1, 0.5, 2}, {0, 2, 1, 3}} {
			r, e := run(func(x float64) (float64, float64, float64) { return x - 1, 1, 0 }, c[0], c[1], c[2], o)
			wantExact(t, r, e, 1, uint32(c[3]))
		}
		o.Xtol, o.Rtol = 0, 0
		r, e := run(func(x float64) (float64, float64, float64) {
			if x == 1 {
				return -1, 0, 0
			}
			return 1, 0, 0
		}, 1, nextUp(1.0), 1, o)
		if e != nil || r.Stop != StopNoProgress || r.Evaluations != 2 {
			t.Fatal(r, e)
		}
	})
}
func TestHalleyRefusesInvalidSecondDerivativesAndSingularCorrection(t *testing.T) {
	for _, d2 := range []float64{math.NaN(), math.Inf(1), -2} {
		var calls []float64
		r, e := Halley(func(x float64) (float64, float64, float64) { calls = append(calls, x); return x - 1, 1, d2 }, 0, 3, 0, DefaultOptions[float64]())
		if e != nil || math.Abs(r.Root-1) >= 1e-11 || len(calls) < 4 || calls[3] != 1.5 {
			t.Fatal(r, e, calls)
		}
	}
}
