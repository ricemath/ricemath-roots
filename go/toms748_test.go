package roots

import (
	"math"
	"testing"
)

func TestTOMS748ReplayF64(t *testing.T) { bracketingReplay(t, TOMS748[float64], false, 204, 9492) }

func TestTOMS748ReplayF32(t *testing.T) { bracketingReplay(t, TOMS748[float32], false, 193, 6156) }

func TestTOMS748ErrorsAndEvaluationCounts(t *testing.T) {
	bracketingErrors(t, TOMS748[float64], 0)
	_, err := TOMS748(func(x float64) float64 { return 1 / (x - 0.5) }, 0, 1, DefaultOptions[float64]())
	wantNonFinite(t, err, 0.5, math.Inf(1))
}

func TestTOMS748EndpointsReversalAndAdjacentFloats(t *testing.T) {
	for _, c := range [][3]float64{{1, 3, 1}, {-1, 1, 2}} {
		r, err := TOMS748(func(x float64) float64 { return x - 1 }, c[0], c[1], DefaultOptions[float64]())
		wantExact(t, r, err, 1, uint32(c[2]))
	}
	r, err := TOMS748(func(x float32) float32 { return float32(x*x) - 2 }, 2, 0, DefaultOptions[float32]())
	if err != nil || fabs(r.Root-float32(math.Sqrt2)) > 4*epsilon[float32]() {
		t.Fatal(r, err)
	}
	strict, e := TOMS748(func(x float64) float64 { return float64(x*x) - 2 }, 1, 2, Options[float64]{MaxIter: 100})
	wantAdjacent(t, strict, e)
}

func tomsHelpers[T Float](t *testing.T) {
	t.Helper()
	eq := func(x, y T) {
		t.Helper()
		if math.Float64bits(float64(x)) != math.Float64bits(float64(y)) {
			t.Fatalf("%g != %g", x, y)
		}
	}
	r, err := TOMS748(func(x T) T { return x - 4 }, 2, 10, DefaultOptions[T]())
	wantExact(t, r, err, T(4), 3)
	eq(r.Root, 4)
	eq(r.Value, 0)
	if r.Iterations != 1 {
		t.Fatal(r)
	}
	r, err = TOMS748(func(x T) T { return x - 0.25 }, 0, 1, Options[T]{Xtol: 1, MaxIter: 1})
	if err != nil || r != (Root[T]{Root: 0, Value: -0.25, Bracket: [2]T{0, 1}, Evaluations: 2, Stop: StopTolerance}) {
		t.Fatal(r, err)
	}
	eq(r.Root, 0)
	for _, c := range [][5]T{{2, -2, 10, 2, 6}, {2, -1, 10, 3, 4}, {4, -3, 12, 1, 10}, {2, 1, 6, 2, -2}, {2, -2, 6, -1, 10}, {2, 0, 6, 2, 2}, {2, -2, 6, 0, 6}} {
		a, b := point[T]{c[0], c[1]}, point[T]{c[2], c[3]}
		eq(secant(a, b), c[4])
		eq(secant(b, a), c[4])
	}
	if isFinite(secant(point[T]{2, 1}, point[T]{6, 1})) {
		t.Fatal("equal secant ordinates")
	}
	cubic := [4]point[T]{{4, -1}, {4.625, -0.5}, {5.875, 0.5}, {8, 1}}
	eq(inverseCubic(cubic), 5)
	for _, scale := range []T{minPositive[T](), maxValue[T]() / 2} {
		scaled := cubic
		for i := range scaled {
			scaled[i].y *= scale
		}
		eq(inverseCubic(scaled), 5)
	}
	eq(inverseCubic([4]point[T]{cubic[3], cubic[2], cubic[1], cubic[0]}), 5)
	eq(inverseCubic([4]point[T]{{-1, -3}, {1, -1}, {3, 1}, {5, 3}}), 2)
	tomsCloseOrdinates(t, cubic, eq)
	for steps := uint32(1); steps <= 3; steps++ {
		eq(quadratic(point[T]{2, -2}, point[T]{10, 2}, point[T]{14, 4}, steps), 6)
	}
	eq(quadratic(point[T]{2, -4}, point[T]{6, 12}, point[T]{8, 32}, 0), 6)
	eq(quadratic(point[T]{2, -4}, point[T]{6, 12}, point[T]{8, 32}, 1), 4.5)
	for steps, expected := range []T{0, 1, 1.5, 1.75} {
		eq(quadratic(point[T]{0, 4}, point[T]{4, 4}, point[T]{6, 16}, uint32(steps)), expected)
	}
}
func TestTOMS748HelpersF64(t *testing.T) { tomsHelpers[float64](t) }
func TestTOMS748HelpersF32(t *testing.T) { tomsHelpers[float32](t) }
func tomsCloseOrdinates[T Float](t *testing.T, cubic [4]point[T], eq func(T, T)) {
	t.Helper()
	for i := range 4 {
		for j := i + 1; j < 4; j++ {
			repeated := cubic
			repeated[j].y = repeated[i].y
			if !math.IsNaN(float64(inverseCubic(repeated))) {
				t.Fatal("repeated ordinate")
			}
		}
	}
	for _, magnitude := range []T{1, 0.5} {
		for _, gap := range []T{31, 32, 33} {
			value := inverseCubic([4]point[T]{{3, magnitude * (1 - T(gap*epsilon[T]()))}, {3, magnitude}, {3, -1}, {3, -0.25}})
			if math.IsNaN(float64(value)) != (gap <= 32) {
				t.Fatal("close ordinates", gap, value)
			}
			if gap > 32 {
				eq(value, 3)
			}
		}
	}
}
