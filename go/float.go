// The helpers in this file use exact or correctly rounded IEEE 754 Abs, Copysign, Ceil,
// Floor and Sqrt. Rounding a correctly rounded float64 square root to float32 also gives
// the correctly rounded float32 square root. These helpers give the bits of the
// libm functions used by the Rust crate.

package roots

import "math"

func is32[T Float]() bool { return bitSize[T]() == 32 }

func epsilon[T Float]() T {
	v := 0x1p-52
	if is32[T]() {
		v = 0x1p-23
	}
	return T(v)
}

func maxValue[T Float]() T {
	v := math.MaxFloat64
	if is32[T]() {
		v = math.MaxFloat32
	}
	return T(v)
}

func minPositive[T Float]() T {
	v := 0x1p-1022
	if is32[T]() {
		v = 0x1p-126
	}
	return T(v)
}

func nextUp[T Float](x T) T {
	if math.IsNaN(float64(x)) || math.IsInf(float64(x), 1) {
		return x
	}
	if is32[T]() {
		if x == 0 {
			return T(math.Float32frombits(1))
		}
		bits := math.Float32bits(float32(x))
		if x > 0 {
			bits++
		} else {
			bits--
		}
		return T(math.Float32frombits(bits))
	}
	if x == 0 {
		return T(math.Float64frombits(1))
	}
	bits := math.Float64bits(float64(x))
	if x > 0 {
		bits++
	} else {
		bits--
	}
	return T(math.Float64frombits(bits))
}

func nextDown[T Float](x T) T { return -nextUp(-x) }

func midpoint[T Float](a, b T) T {
	m := (a + b) * T(0.5)
	if isFinite(m) {
		return m
	}
	return T(a*0.5) + T(b*0.5)
}

func oppositeSigns[T Float](a, b T) bool { return (a < 0 && b > 0) || (a > 0 && b < 0) }

func fmin[T Float](a, b T) T {
	if math.IsNaN(float64(a)) || b < a {
		return b
	}
	return a
}

func fmax[T Float](a, b T) T {
	if math.IsNaN(float64(a)) || b > a {
		return b
	}
	return a
}

func isFinite[T Float](x T) bool    { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func fabs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func copysign[T Float](x, sign T) T { return T(math.Copysign(float64(x), float64(sign))) }
func ceil[T Float](x T) T           { return T(math.Ceil(float64(x))) }
func floor[T Float](x T) T          { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T           { return T(math.Sqrt(float64(x))) }
