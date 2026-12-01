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
	for i := 0; i < len(log2Bits); i += 2 {
		r := log2Bits[i : i+2]
		if got := math.Float64bits(log2(math.Float64frombits(r[0]))); got != r[1] {
			t.Errorf("log2(%x): %x want %x", r[0], got, r[1])
		}
	}
	for i := 0; i < len(log2fBits); i += 2 {
		r := log2fBits[i : i+2]
		if got := math.Float32bits(log2f(math.Float32frombits(r[0]))); got != r[1] {
			t.Errorf("log2f(%x): %x want %x", r[0], got, r[1])
		}
	}
}

func TestLog2SpecialCases(t *testing.T) {
	for _, x := range []float64{0, math.Copysign(0, -1), -1, math.Inf(-1), math.Inf(1), math.NaN(), 1} {
		want := math.Log2(x)
		for _, got := range []float64{log2(x), float64(log2f(float32(x))), log2T(x), float64(log2T(float32(x)))} {
			if !(math.IsNaN(got) && math.IsNaN(want)) && math.Float64bits(got) != math.Float64bits(want) {
				t.Fatalf("log2(%g)=%g want %g", x, got, want)
			}
		}
	}
}

func TestLog2ULP(t *testing.T) {
	different := 0
	for i := uint64(0); i < 100003; i++ {
		// Stratify across 132 exponent bins, varying the significand in each.
		bits := uint64(1) + (i%132)*(uint64(0x7feffffffffffffe)/132) + (i/132)*0x123456789
		x := math.Float64frombits(bits)
		got, want := log2(x), math.Log2(x)
		if math.Float64bits(got) != math.Float64bits(want) {
			different++
		}
		a, b := math.Float64bits(got), math.Float64bits(want)
		if a > b {
			a, b = b, a
		}
		if b-a > 1 {
			t.Fatalf("%x: %g versus %g (%d ulp)", bits, got, want, b-a)
		}
	}
	t.Logf("%d of 100003 inputs differ from math.Log2", different)
}

var log2Bits = []uint64{
	0x0000000000000001, 0xc090c80000000000, 0x0000000000000002, 0xc090c40000000000, 0x0000000000000003, 0xc090c1a8ff971811, 0x000fffffffffffff, 0xc08ff00000000000, 0x0010000000000000, 0xc08ff00000000000, 0x3ff0000000000001, 0x3cb71547652b82fd, 0x3fffffffffffffff, 0x3fefffffffffffff, 0x4008000000000000, 0x3ff95c01a39fbd68,
	0x4024000000000000, 0x400a934f0979a371, 0x7e37e43c8800759c, 0x408f24a09f1a8b89, 0x3fe6666666666666, 0xbfe0776228967d13, 0x3fe0000000000000, 0xbff0000000000000, 0x3ff0000000000000, 0x0000000000000000, 0x4000000000000000, 0x3ff0000000000000, 0x7fefffffffffffff, 0x4090000000000000, 0x01a56e1fc2f8f359, 0xc08f24a09f1a8b89,
	0x3ff8000000000000, 0x3fe2b803473f7ad1, 0x3fb999999999999a, 0xc00a934f0979a371, 0x4010000000000000, 0x4000000000000000, 0x4020000000000000, 0x4008000000000000, 0x4030000000000000, 0x4010000000000000, 0x3fd0000000000000, 0xc000000000000000, 0x4090000000000001, 0x4024000000000000, 0x408ffffffffffffe, 0x4024000000000000,
	0x3f50000000000001, 0xc024000000000000, 0x3f4ffffffffffffe, 0xc024000000000000, 0x3ff6a09e667f3bcd, 0x3fe0000000000001, 0x3fefffffffffffff, 0xbca71547652b82fe,
}

var log2fBits = []uint32{
	0x00000001, 0xc3150000, 0x00000002, 0xc3140000, 0x00000003, 0xc3136a40, 0x007fffff, 0xc2fc0000, 0x00800000, 0xc2fc0000, 0x3f800001, 0x3438aa3a, 0x3fffffff, 0x3f7fffff, 0x40400000, 0x3fcae00d,
	0x41200000, 0x40549a78, 0x7149f2ca, 0x42c750d1, 0x3f333333, 0xbf03bb12, 0x3f000000, 0xbf800000, 0x3f800000, 0x00000000, 0x40000000, 0x3f800000, 0x7f7fffff, 0x43000000, 0x0da24260, 0xc2c750d1,
	0x3fc00000, 0x3f15c01a, 0x3dcccccd, 0xc0549a78, 0x40800000, 0x40000000, 0x41000000, 0x40400000, 0x41800000, 0x40800000, 0x3e800000, 0xc0000000, 0x44800001, 0x41200000, 0x447ffffe, 0x41200000,
	0x3a800001, 0xc1200000, 0x3a7ffffe, 0xc1200000, 0x3fb504f3, 0x3f000000, 0x3f7fffff, 0xb3b8aa3c,
}
