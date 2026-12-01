//go:build cgo

package rootscgo

// #include "ricemath_roots.h"
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	roots "github.com/ricemath/ricemath-roots-rust/go"
)

type callbackState[T roots.Float] struct {
	f          func(T) (T, T, T)
	panicValue any
	panicked   bool
}

func invoke[T roots.Float](x T, ctx unsafe.Pointer) (v, d, dd T) {
	//nolint:gosec // C passes back the pointer to the live integer handle supplied by run.
	state := (*cgo.Handle)(ctx).Value().(*callbackState[T])
	v, d, dd = T(math.NaN()), T(math.NaN()), T(math.NaN())
	if state.panicked {
		return
	}
	completed := false
	defer func() {
		if !completed {
			state.panicValue = recover()
			state.panicked = true
		}
	}()
	v, d, dd = state.f(x)
	completed = true
	return
}

//export callback64
func callback64(x C.double, ctx unsafe.Pointer) C.double {
	v, _, _ := invoke(float64(x), ctx)
	return C.double(v)
}

//export callbackD164
func callbackD164(x C.double, ctx unsafe.Pointer, v, d *C.double) {
	a, b, _ := invoke(float64(x), ctx)
	*v, *d = C.double(a), C.double(b)
}

//export callbackD264
func callbackD264(x C.double, ctx unsafe.Pointer, v, d, dd *C.double) {
	a, b, c := invoke(float64(x), ctx)
	*v, *d, *dd = C.double(a), C.double(b), C.double(c)
}

//export callback32
func callback32(x C.float, ctx unsafe.Pointer) C.float {
	v, _, _ := invoke(float32(x), ctx)
	return C.float(v)
}

//export callbackD132
func callbackD132(x C.float, ctx unsafe.Pointer, v, d *C.float) {
	a, b, _ := invoke(float32(x), ctx)
	*v, *d = C.float(a), C.float(b)
}

//export callbackD232
func callbackD232(x C.float, ctx unsafe.Pointer, v, d, dd *C.float) {
	a, b, c := invoke(float32(x), ctx)
	*v, *d, *dd = C.float(a), C.float(b), C.float(c)
}
