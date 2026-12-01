package roots

import (
	"math"
	"testing"
)

func TestLog2Powers(t *testing.T) {
	for k := -1074; k <= 1023; k++ {
		if got := log2(math.Ldexp(1, k)); got != float64(k) {
			t.Fatalf("exponent %d: %g", k, got)
		}
	}
	for k := -149; k <= 127; k++ {
		if got := log2f(float32(math.Ldexp(1, k))); got != float32(k) {
			t.Fatalf("exponent %d: %g", k, got)
		}
	}
}

func TestLog2Bits(t *testing.T) {
	for _, r := range log2Bits {
		if got := math.Float64bits(log2(math.Float64frombits(r[0]))); got != r[1] {
			t.Errorf("log2(%x): %x want %x", r[0], got, r[1])
		}
	}
	for _, r := range log2fBits {
		if got := math.Float32bits(log2f(math.Float32frombits(r[0]))); got != r[1] {
			t.Errorf("log2f(%x): %x want %x", r[0], got, r[1])
		}
	}
}
func TestLog2SpecialCases(t *testing.T) {
	for _, x := range []float64{0, math.Copysign(0, -1), -1, math.Inf(-1), math.Inf(1), math.NaN(), 1} {
		for _, got := range []float64{log2(x), float64(log2f(float32(x))), log2T(x), float64(log2T(float32(x)))} {
			switch {
			case x == 0:
				if !math.IsInf(got, -1) {
					t.Fatalf("zero: %g", got)
				}
			case x < 0 || math.IsNaN(x):
				if !math.IsNaN(got) {
					t.Fatalf("negative/NaN: %g", got)
				}
			case math.IsInf(x, 1):
				if !math.IsInf(got, 1) {
					t.Fatalf("infinity: %g", got)
				}
			default:
				if math.Float64bits(got) != 0 {
					t.Fatalf("one: %g", got)
				}
			}
		}
	}
}
func TestLog2ULP(t *testing.T) {
	different := 0
	for i := uint64(0); i < 100003; i++ {
		bits := uint64(1) + i*(uint64(0x7feffffffffffffe)/100002)
		x := math.Float64frombits(bits)
		got, want := log2(x), math.Log2(x)
		a, b := math.Float64bits(got), math.Float64bits(want)
		if a != b {
			different++
		}
		if a > b {
			a, b = b, a
		}
		if b-a > 1 {
			t.Fatalf("%x: %g versus %g (%d ulp)", bits, got, want, b-a)
		}
	}
	t.Logf("%d of 100003 inputs differ from math.Log2", different)
}
