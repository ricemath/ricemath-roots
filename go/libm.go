/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunSoft, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunPro, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
package roots

import "math"

// log2 ports libm 0.2.16 src/math/log2.rs (FreeBSD e_log2.c) to Go.
func log2(x float64) float64 {
	const (
		ivln2hi                           = 1.44269504072144627571e+00
		ivln2lo                           = 1.67517131648865118353e-10
		lg1, lg2, lg3, lg4, lg5, lg6, lg7 = 6.666666666666735130e-01, 3.999999999940941908e-01, 2.857142874366239149e-01, 2.222219843214978396e-01, 1.818357216161805012e-01, 1.531383769920937332e-01, 1.479819860511658591e-01
	)
	ui := math.Float64bits(x)
	hx, k := uint32(ui>>32), 0
	if hx < 0x00100000 || hx>>31 > 0 {
		if ui<<1 == 0 {
			return -1 / (x * x)
		}
		if hx>>31 > 0 {
			return (x - x) / float64(0)
		}
		k -= 54
		x *= 0x1p54
		ui = math.Float64bits(x)
		hx = uint32(ui >> 32)
	} else if hx >= 0x7ff00000 {
		return x
	} else if hx == 0x3ff00000 && ui<<32 == 0 {
		return 0
	}
	hx += 0x3ff00000 - 0x3fe6a09e
	k += int(hx>>20) - 0x3ff
	hx = (hx & 0x000fffff) + 0x3fe6a09e
	x = math.Float64frombits(uint64(hx)<<32 | (ui & 0xffffffff))
	f := x - 1
	hfsq := float64(0.5 * f * f)
	s := f / (2 + f)
	z := float64(s * s)
	w := float64(z * z)
	t1 := float64(w * (lg2 + float64(w*(lg4+float64(w*lg6)))))
	t2 := float64(z * (lg1 + float64(w*(lg3+float64(w*(lg5+float64(w*lg7)))))))
	r := t2 + t1
	hi := math.Float64frombits(math.Float64bits(f-hfsq) & 0xffffffff00000000)
	lo := f - hi - hfsq + float64(s*(hfsq+r))
	valHi := float64(hi * ivln2hi)
	valLo := float64((lo+hi)*ivln2lo) + float64(lo*ivln2hi)
	y := float64(k)
	w = y + valHi
	valLo += (y - w) + valHi
	valHi = w
	return valLo + valHi
}

// log2f ports libm 0.2.16 src/math/log2f.rs (FreeBSD e_log2f.c) to Go.
func log2f(x float32) float32 {
	const (
		ivln2hi            float32 = 1.4428710938e+00
		ivln2lo            float32 = -1.7605285393e-04
		lg1, lg2, lg3, lg4 float32 = 0.66666662693, 0.40000972152, 0.28498786688, 0.24279078841
	)
	ix, k := math.Float32bits(x), 0
	if ix < 0x00800000 || ix>>31 > 0 {
		if ix<<1 == 0 {
			return -1 / (x * x)
		}
		if ix>>31 > 0 {
			return (x - x) / float32(0)
		}
		k -= 25
		x *= 0x1p25
		ix = math.Float32bits(x)
	} else if ix >= 0x7f800000 {
		return x
	} else if ix == 0x3f800000 {
		return 0
	}
	ix += 0x3f800000 - 0x3f3504f3
	k += int(ix>>23) - 0x7f
	ix = (ix & 0x007fffff) + 0x3f3504f3
	x = math.Float32frombits(ix)
	f := x - 1
	s := f / (2 + f)
	z := float32(s * s)
	w := float32(z * z)
	t1 := float32(w * (lg2 + float32(w*lg4)))
	t2 := float32(z * (lg1 + float32(w*lg3)))
	r := t2 + t1
	hfsq := float32(0.5 * f * f)
	hi := math.Float32frombits(math.Float32bits(f-hfsq) & 0xfffff000)
	lo := f - hi - hfsq + float32(s*(hfsq+r))
	return float32((lo+hi)*ivln2lo) + float32(lo*ivln2hi) + float32(hi*ivln2hi) + float32(k)
}

func log2T[T Float](x T) T {
	if is32[T]() {
		return T(log2f(float32(x)))
	}
	return T(log2(float64(x)))
}
