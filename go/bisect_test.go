package roots

import (
	"errors"
	"math"
	"testing"
)

func checkNext[T Float](t *testing.T) {
	t.Helper()
	if nextUp(T(1)) != 1+epsilon[T]() || nextDown(T(1)) != 1-epsilon[T]()/2 ||
		nextUp(T(0)) <= 0 || nextDown(T(0)) != -nextUp(T(0)) ||
		nextUp(T(math.Copysign(0, -1))) != nextUp(T(0)) ||
		nextDown(nextUp(T(0))) != 0 || !math.IsInf(float64(nextUp(maxValue[T]())), 1) ||
		nextUp(T(math.Inf(-1))) != -maxValue[T]() {
		t.Fatal("next float rules")
	}
	if nextUp(T(0)) >= minPositive[T]() || nextUp(T(-1)) != -nextDown(T(1)) ||
		!math.IsInf(float64(nextUp(T(math.Inf(1)))), 1) ||
		!math.IsNaN(float64(nextUp(T(math.NaN())))) {
		t.Fatal("next float extremes")
	}
}

func checkFloat[T Float](t *testing.T) {
	t.Helper()
	checkNext[T](t)
	if midpoint(-maxValue[T](), maxValue[T]()) != 0 ||
		midpoint(maxValue[T](), maxValue[T]()) != maxValue[T]() || midpoint(T(1), T(2)) != 1.5 {
		t.Fatal("midpoint overflow")
	}
	if !oppositeSigns(T(-1), T(2)) || oppositeSigns(T(0), T(2)) ||
		oppositeSigns(T(math.Copysign(0, -1)), T(-2)) || oppositeSigns(T(math.NaN()), T(2)) {
		t.Fatal("opposite signs")
	}
	if fmin(T(math.NaN()), T(2)) != 2 || fmax(T(2), T(math.NaN())) != 2 ||
		fmin(T(2), T(1)) != 1 || fmax(T(1), T(2)) != 2 ||
		!math.IsNaN(float64(fmin(T(math.NaN()), T(math.NaN())))) {
		t.Fatal("min/max NaN rules")
	}
	if sqrt(T(4)) != 2 || copysign(T(3), T(math.Copysign(0, -1))) != -3 ||
		math.Signbit(float64(fabs(T(math.Copysign(0, -1))))) ||
		ceil(T(1.5)) != 2 || floor(T(-1.5)) != -2 || !isFinite(maxValue[T]()) {
		t.Fatal("math helpers")
	}
}

func TestFloatNextMidpointOpposite(t *testing.T) {
	checkFloat[float32](t)
	checkFloat[float64](t)
	type single float32
	checkFloat[single](t)
	if !is32[single]() || is32[float64]() || nextUp(float64(0)) != math.SmallestNonzeroFloat64 ||
		nextUp(float32(0)) != math.SmallestNonzeroFloat32 {
		t.Fatal("float formats and subnormals")
	}
}

func TestStartOrdersAndChecks(t *testing.T) {
	n := uint32(0)
	var calls []float64
	s, err := start(func(x float64) float64 { calls = append(calls, x); return x - 1 }, 3, 0, DefaultOptions[float64](), &n)
	if err != nil || s.done != nil || s.Lo != 0 || s.Hi != 3 || s.FLo != -1 || s.FHi != 2 || n != 2 ||
		len(calls) != 2 || calls[0] != 0 || calls[1] != 3 {
		t.Fatalf("start = %+v, %v, calls %v", s, err, calls)
	}
}

func TestStartFindsRootAtEnd(t *testing.T) {
	for _, ends := range [][2]float64{{1, 3}, {0, 1}, {1, 1}} {
		r, err := Bisect(func(x float64) float64 { return x - 1 }, ends[0], ends[1], DefaultOptions[float64]())
		want := uint32(1)
		if ends[0] == 0 {
			want = 2
		}
		if err != nil || r.Root != 1 || r.Value != 0 || r.Stop != StopExactZero ||
			r.Bracket != [2]float64{1, 1} || r.Iterations != 0 || r.Evaluations != want {
			t.Fatalf("endpoint = %+v, %v", r, err)
		}
	}
}

func TestStartErrors(t *testing.T) {
	o := DefaultOptions[float64]()
	_, err := Bisect(func(x float64) float64 { return float64(x*x) + 1 }, -1, 1, o)
	var same *NoSignChangeError[float64]
	if !errors.Is(err, ErrNoSignChange) || !errors.As(err, &same) || same.FLo != 2 || same.FHi != 2 {
		t.Fatal(err)
	}
	for _, value := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		n := uint32(0)
		_, err = eval(func(float64) float64 { return value }, -1.0, &n)
		var bad *NonFiniteValueError[float64]
		if !errors.As(err, &bad) || bad.X != -1 || n != 1 {
			t.Fatal(err, n)
		}
		calls := 0
		_, err = Bisect(func(x float64) float64 { calls++; return x }, value, 1, o)
		if !errors.Is(err, ErrInvalidInput) || calls != 0 {
			t.Fatal(err, calls)
		}
	}
	o.MaxIter = 0
	_, err = Bisect(func(float64) float64 { t.Fatal("invalid options called f"); return 0 }, math.NaN(), 1, o)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Reason != "max_iter must be at least 1" {
		t.Fatal(err)
	}
}

func TestBisectRoots(t *testing.T) {
	for _, c := range []struct {
		f          func(float64) float64
		a, b, want float64
	}{
		{func(x float64) float64 { return float64(x*x*x) - float64(2*x) - 5 }, 2, 3, 2.0945514815423265},
		{func(x float64) float64 { return float64(x*x) - 2 }, 0, 2, math.Sqrt2},
		{func(x float64) float64 { return float64(x*x) - 2 }, 2, 0, math.Sqrt2},
	} {
		r, err := Bisect(c.f, c.a, c.b, DefaultOptions[float64]())
		if err != nil || r.Stop != StopTolerance || math.Abs(r.Root-c.want) > 1e-11 ||
			r.Value != c.f(r.Root) || r.Evaluations != r.Iterations+2 ||
			r.Root < r.Bracket[0] || r.Root > r.Bracket[1] ||
			!DefaultOptions[float64]().Converged(r.Bracket[0], r.Bracket[1], r.Root) {
			t.Fatalf("root = %+v, %v", r, err)
		}
	}
	r, err := Bisect(func(x float32) float32 { return float32(x*x) - 2 }, 0, 2, DefaultOptions[float32]())
	if err != nil || math.Abs(float64(r.Root)-math.Sqrt2) > 4*0x1p-23 {
		t.Fatal(r, err)
	}
}

func TestBisectStopsAndErrors(t *testing.T) {
	o := DefaultOptions[float64]()
	for _, c := range []struct {
		a, b, shift float64
		limit       uint32
	}{
		{-math.MaxFloat64, math.MaxFloat64, 1, 100}, {0, 1, 0.3, 1},
	} {
		o.MaxIter = c.limit
		_, err := Bisect(func(x float64) float64 { return x - c.shift }, c.a, c.b, o)
		var limit *IterationLimitError[float64]
		if !errors.Is(err, ErrIterationLimit) || !errors.As(err, &limit) ||
			limit.Best < limit.Bracket[0] || limit.Best > limit.Bracket[1] ||
			limit.Iterations != c.limit || limit.Evaluations != c.limit+2 {
			t.Fatal(err)
		}
	}
	o = Options[float64]{MaxIter: 2000}
	r, err := Bisect(func(x float64) float64 { return float64(x*x) - 2 }, 1, 2, o)
	if err != nil || r.Stop != StopNoProgress || nextUp(r.Bracket[0]) != r.Bracket[1] {
		t.Fatal(r, err)
	}
	r, err = Bisect(func(x float64) float64 { return x - 2 }, 0, 4, o)
	if err != nil || r.Stop != StopExactZero || r.Root != 2 || r.Evaluations != 3 || r.Iterations != 1 {
		t.Fatal(r, err)
	}
	_, err = Bisect(func(x float64) float64 { return 1 / (x - 0.5) }, -1, 2, o)
	var bad *NonFiniteValueError[float64]
	if !errors.As(err, &bad) || bad.X != 0.5 {
		t.Fatal(err)
	}
}
