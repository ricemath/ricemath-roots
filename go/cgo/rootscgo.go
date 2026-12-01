//go:build cgo

package rootscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_roots_capi.a -ldl -lpthread -lm
#include "ricemath_roots.h"
#include <string.h>
extern double callback64(double, void*);
extern void callbackD164(double, void*, double*, double*);
extern void callbackD264(double, void*, double*, double*, double*);
extern float callback32(float, void*);
extern void callbackD132(float, void*, float*, float*);
extern void callbackD232(float, void*, float*, float*, float*);
typedef struct { rm_roots_result result; rm_roots_error error; int32_t status; } bridge;
static bridge run64(int method, void *ctx, double a, double b, double x,
    double xtol, double rtol, uint32_t limit) {
    rm_roots_options o = {xtol, rtol, limit};
    rm_roots_result r = {0};
    rm_roots_error e = {0};
    rm_roots_bracket br = {0};
    int32_t status;
    switch (method) {
    case 0: status = rm_roots_bisect_detail(callback64, ctx, a, b, &o, &r, &e); break;
    case 1: status = rm_roots_brent_detail(callback64, ctx, a, b, &o, &r, &e); break;
    case 2: status = rm_roots_toms748_detail(callback64, ctx, a, b, &o, &r, &e); break;
    case 3: status = rm_roots_chandrupatla_detail(callback64, ctx, a, b, &o, &r, &e); break;
    case 4: status = rm_roots_itp_detail(callback64, ctx, a, b, &o, &r, &e); break;
    case 5: status = rm_roots_ridders_detail(callback64, ctx, a, b, &o, &r, &e); break;
    case 6: status = rm_roots_newton_detail(callbackD164, ctx, a, b, x, &o, &r, &e); break;
    case 7: status = rm_roots_halley_detail(callbackD264, ctx, a, b, x, &o, &r, &e); break;
    case 8: status = rm_roots_expand_bracket_detail(callback64, ctx, a, b, x, limit, &br, &e); break;
    default: status = RM_ROOTS_UNKNOWN_ERROR;
    }
    if (method == 8 && status == 0) { r.lo = br.lo; r.hi = br.hi; r.root = br.f_lo; r.value = br.f_hi; r.evaluations = br.evaluations; }
    bridge out = {{r.root, r.value, r.lo, r.hi, r.iterations, r.evaluations, r.stop},
        {e.status, e.x, e.value, e.lo, e.hi, e.f_lo, e.f_hi, {0}}, status};
    memcpy(out.error.reason, e.reason, sizeof(e.reason));
    return out;
}
static bridge run32(int method, void *ctx, float a, float b, float x,
    float xtol, float rtol, uint32_t limit) {
    rm_roots_options_f32 o = {xtol, rtol, limit};
    rm_roots_result_f32 r = {0};
    rm_roots_error_f32 e = {0};
    rm_roots_bracket_f32 br = {0};
    int32_t status;
    switch (method) {
    case 0: status = rm_roots_bisect_detail_f32(callback32, ctx, a, b, &o, &r, &e); break;
    case 1: status = rm_roots_brent_detail_f32(callback32, ctx, a, b, &o, &r, &e); break;
    case 2: status = rm_roots_toms748_detail_f32(callback32, ctx, a, b, &o, &r, &e); break;
    case 3: status = rm_roots_chandrupatla_detail_f32(callback32, ctx, a, b, &o, &r, &e); break;
    case 4: status = rm_roots_itp_detail_f32(callback32, ctx, a, b, &o, &r, &e); break;
    case 5: status = rm_roots_ridders_detail_f32(callback32, ctx, a, b, &o, &r, &e); break;
    case 6: status = rm_roots_newton_detail_f32(callbackD132, ctx, a, b, x, &o, &r, &e); break;
    case 7: status = rm_roots_halley_detail_f32(callbackD232, ctx, a, b, x, &o, &r, &e); break;
    case 8: status = rm_roots_expand_bracket_detail_f32(callback32, ctx, a, b, x, limit, &br, &e); break;
    default: status = RM_ROOTS_UNKNOWN_ERROR;
    }
    if (method == 8 && status == 0) { r.lo = br.lo; r.hi = br.hi; r.root = br.f_lo; r.value = br.f_hi; r.evaluations = br.evaluations; }
    bridge out = {{r.root, r.value, r.lo, r.hi, r.iterations, r.evaluations, r.stop},
        {e.status, e.x, e.value, e.lo, e.hi, e.f_lo, e.f_hi, {0}}, status};
    memcpy(out.error.reason, e.reason, sizeof(e.reason));
    return out;
}
*/
import "C"

import (
	"fmt"
	"runtime/cgo"
	"unsafe"

	roots "github.com/ricemath/ricemath-roots-rust/go"
)

func run[T roots.Float](method int, f func(T) (T, T, T), a, b, x T, o roots.Options[T]) (roots.Root[T], error) {
	state := &callbackState[T]{f: f}
	h := cgo.NewHandle(state)
	defer h.Delete()
	//nolint:gosec // ctx points to an integer handle, with no Go pointers, until C returns.
	ctx := unsafe.Pointer(&h)
	var out C.bridge
	if _, single := any(a).(float32); single {
		out = C.run32(C.int(method), ctx, C.float(a), C.float(b), C.float(x), C.float(o.Xtol), C.float(o.Rtol), C.uint32_t(o.MaxIter))
	} else {
		out = C.run64(C.int(method), ctx, C.double(a), C.double(b), C.double(x), C.double(o.Xtol), C.double(o.Rtol), C.uint32_t(o.MaxIter))
	}
	if state.panicked {
		panic(state.panicValue)
	}
	r, e := out.result, out.error
	result := roots.Root[T]{Root: T(r.root), Value: T(r.value), Bracket: [2]T{T(r.lo), T(r.hi)}, Iterations: uint32(r.iterations), Evaluations: uint32(r.evaluations), Stop: roots.Stop(r.stop)}
	switch out.status {
	case C.RM_ROOTS_OK:
		return result, nil
	case C.RM_ROOTS_NO_SIGN_CHANGE:
		return roots.Root[T]{}, &roots.NoSignChangeError[T]{Lo: T(e.lo), Hi: T(e.hi), FLo: T(e.f_lo), FHi: T(e.f_hi)}
	case C.RM_ROOTS_NON_FINITE_VALUE:
		return roots.Root[T]{}, &roots.NonFiniteValueError[T]{X: T(e.x), Value: T(e.value)}
	case C.RM_ROOTS_INVALID_INPUT:
		return roots.Root[T]{}, &roots.InvalidInputError{Reason: C.GoString(&e.reason[0])}
	case C.RM_ROOTS_ITERATION_LIMIT:
		return roots.Root[T]{}, &roots.IterationLimitError[T]{Best: T(e.x), Bracket: [2]T{T(e.lo), T(e.hi)}, Iterations: uint32(r.iterations), Evaluations: uint32(r.evaluations)}
	default:
		return roots.Root[T]{}, fmt.Errorf("rootscgo: status %d (%s)", out.status, C.GoString(C.rm_roots_status_name(out.status)))
	}
}
func valueOnly[T roots.Float](f func(T) T) func(T) (T, T, T) {
	return func(x T) (T, T, T) { return f(x), 0, 0 }
}

// Bisect calls the C library Bisect solver for float64.
func Bisect(f func(float64) float64, a, b float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(0, valueOnly(f), a, b, 0, o)
}

// Brent calls the C library Brent solver for float64.
func Brent(f func(float64) float64, a, b float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(1, valueOnly(f), a, b, 0, o)
}

// TOMS748 calls the C library TOMS748 solver for float64.
func TOMS748(f func(float64) float64, a, b float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(2, valueOnly(f), a, b, 0, o)
}

// Chandrupatla calls the C library Chandrupatla solver for float64.
func Chandrupatla(f func(float64) float64, a, b float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(3, valueOnly(f), a, b, 0, o)
}

// ITP calls the C library ITP solver for float64.
func ITP(f func(float64) float64, a, b float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(4, valueOnly(f), a, b, 0, o)
}

// Ridders calls the C library Ridders solver for float64.
func Ridders(f func(float64) float64, a, b float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(5, valueOnly(f), a, b, 0, o)
}

// Newton calls the C library Newton solver for float64.
func Newton(f func(float64) (float64, float64), a, b, x float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(6, func(x float64) (float64, float64, float64) { v, d := f(x); return v, d, 0 }, a, b, x, o)
}

// Halley calls the C library Halley solver for float64.
func Halley(f func(float64) (float64, float64, float64), a, b, x float64, o roots.Options[float64]) (roots.Root[float64], error) {
	return run(7, f, a, b, x, o)
}

// ExpandBracket calls the C library ExpandBracket solver for float64.
func ExpandBracket(f func(float64) float64, a, b, factor float64, maxSteps uint32) (roots.Bracket[float64], error) {
	r, e := run(8, valueOnly(f), a, b, factor, roots.Options[float64]{MaxIter: maxSteps})
	return roots.Bracket[float64]{Lo: r.Bracket[0], Hi: r.Bracket[1], FLo: r.Root, FHi: r.Value, Evaluations: r.Evaluations}, e
}

// BisectF32 calls the C library Bisect solver for float32.
func BisectF32(f func(float32) float32, a, b float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(0, valueOnly(f), a, b, 0, o)
}

// BrentF32 calls the C library Brent solver for float32.
func BrentF32(f func(float32) float32, a, b float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(1, valueOnly(f), a, b, 0, o)
}

// TOMS748F32 calls the C library TOMS748 solver for float32.
func TOMS748F32(f func(float32) float32, a, b float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(2, valueOnly(f), a, b, 0, o)
}

// ChandrupatlaF32 calls the C library Chandrupatla solver for float32.
func ChandrupatlaF32(f func(float32) float32, a, b float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(3, valueOnly(f), a, b, 0, o)
}

// ITPF32 calls the C library ITP solver for float32.
func ITPF32(f func(float32) float32, a, b float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(4, valueOnly(f), a, b, 0, o)
}

// RiddersF32 calls the C library Ridders solver for float32.
func RiddersF32(f func(float32) float32, a, b float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(5, valueOnly(f), a, b, 0, o)
}

// NewtonF32 calls the C library Newton solver for float32.
func NewtonF32(f func(float32) (float32, float32), a, b, x float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(6, func(x float32) (float32, float32, float32) { v, d := f(x); return v, d, 0 }, a, b, x, o)
}

// HalleyF32 calls the C library Halley solver for float32.
func HalleyF32(f func(float32) (float32, float32, float32), a, b, x float32, o roots.Options[float32]) (roots.Root[float32], error) {
	return run(7, f, a, b, x, o)
}

// ExpandBracketF32 calls the C library ExpandBracket solver for float32.
func ExpandBracketF32(f func(float32) float32, a, b, factor float32, maxSteps uint32) (roots.Bracket[float32], error) {
	r, e := run(8, valueOnly(f), a, b, factor, roots.Options[float32]{MaxIter: maxSteps})
	return roots.Bracket[float32]{Lo: r.Bracket[0], Hi: r.Bracket[1], FLo: r.Root, FHi: r.Value, Evaluations: r.Evaluations}, e
}
