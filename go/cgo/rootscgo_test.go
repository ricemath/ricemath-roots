//go:build cgo

package rootscgo

import (
	"errors"
	"math"
	"reflect"
	"testing"

	roots "github.com/ricemath/ricemath-roots-rust/go"
	"github.com/ricemath/ricemath-roots-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-roots-rust/go/internal/fixture"
)

type solver[T roots.Float] func(func(T) (T, T, T), T, T, T, roots.Options[T]) (roots.Root[T], error)

func solvers[T roots.Float](simple []func(func(T) T, T, T, roots.Options[T]) (roots.Root[T], error), newton func(func(T) (T, T), T, T, T, roots.Options[T]) (roots.Root[T], error), halley solver[T], expand func(func(T) T, T, T, T, uint32) (roots.Bracket[T], error)) []solver[T] {
	out := make([]solver[T], 0, 9)
	for _, s := range simple {
		out = append(out, func(f func(T) (T, T, T), a, b, _ T, o roots.Options[T]) (roots.Root[T], error) {
			return s(func(x T) T { v, _, _ := f(x); return v }, a, b, o)
		})
	}
	return append(out, func(f func(T) (T, T, T), a, b, x T, o roots.Options[T]) (roots.Root[T], error) {
		return newton(func(x T) (T, T) { v, d, _ := f(x); return v, d }, a, b, x, o)
	}, halley, func(f func(T) (T, T, T), a, b, _ T, o roots.Options[T]) (roots.Root[T], error) {
		value := func(x T) T { v, _, _ := f(x); return v }
		br, e := expand(value, a, b, 2, 60)
		if e != nil {
			return roots.Root[T]{}, e
		}
		return simple[0](value, br.Lo, br.Hi, o)
	})
}

func agreement[T roots.Float](t *testing.T, name string, c []solver[T]) {
	t.Helper()
	g := solvers([]func(func(T) T, T, T, roots.Options[T]) (roots.Root[T], error){roots.Bisect[T], roots.Brent[T], roots.TOMS748[T], roots.Chandrupatla[T], roots.ITP[T], roots.Ridders[T]}, roots.Newton[T], roots.Halley[T], roots.ExpandBracket[T])
	table, e := fixture.Read("../../tests/fixtures/" + name)
	if e != nil {
		t.Fatal(e)
	}
	equal, total := 0, 0
	for method := range g {
		for _, fields := range table.Rows {
			number := func(i int) float64 {
				v, _, err := fixture.Float(fields[i])
				if err != nil {
					t.Fatal(err)
				}
				return v
			}
			params, err := fixture.Floats(fields[2])
			if err != nil {
				t.Fatal(err)
			}
			p := catalog.Problem{Family: fields[1], Params: params}
			a, b, x := T(number(3)), T(number(4)), T(number(5))
			if _, ok := p.D1(float64(a)); method >= 6 && method <= 7 && (!ok || fields[5] == "-") {
				continue
			}
			f := func(x T) (T, T, T) {
				d, _ := p.D1(float64(x))
				dd, _ := p.D2(float64(x))
				return T(p.F(float64(x))), T(d), T(dd)
			}
			o := roots.DefaultOptions[T]()
			r, ge := g[method](f, a, b, x, o)
			s, ce := c[method](f, a, b, x, o)
			if ge != nil || ce != nil {
				t.Fatalf("%s method %d: Go %v C %v", fields[0], method, ge, ce)
			}
			width := func(r roots.Root[T]) float64 {
				if r.Stop == roots.StopExactZero {
					return 0
				}
				return float64(r.Bracket[1]) - float64(r.Bracket[0])
			}
			eps, tiny := 0x1p-52, math.SmallestNonzeroFloat64
			if _, single := any(a).(float32); single {
				eps, tiny = 0x1p-23, math.SmallestNonzeroFloat32
			}
			slack := 2 * math.Max(math.Abs(number(6))*eps, tiny)
			if math.Abs(float64(r.Root)-float64(s.Root)) > width(r)+width(s)+2*number(10)+2*slack || r.Stop != s.Stop {
				t.Fatalf("%s method %d: Go %+v C %+v", fields[0], method, r, s)
			}
			total++
			if math.Float64bits(float64(r.Root)) == math.Float64bits(float64(s.Root)) {
				equal++
			}
		}
	}
	t.Logf("%s: equal root bits %d/%d", name, equal, total)
	errorsAndPanics(t, g, c)
}

func errorsAndPanics[T roots.Float](t *testing.T, g, c []solver[T]) {
	t.Helper()
	for i, s := range c {
		f := func(x T) (T, T, T) { return T(x*x) + 1, 2 * x, 2 }
		o := roots.DefaultOptions[T]()
		_, ge := g[i](f, -1, 1, 0, o)
		_, ce := s(f, -1, 1, 0, o)
		if !errors.Is(ce, roots.ErrNoSignChange) || !reflect.DeepEqual(ge, ce) {
			t.Fatalf("method %d: Go %v C %v", i, ge, ce)
		}
		_, ce = s(f, T(math.NaN()), 1, 0, o)
		var invalid *roots.InvalidInputError
		if !errors.Is(ce, roots.ErrInvalidInput) || !errors.As(ce, &invalid) || invalid.Reason != reason(i) {
			t.Fatal(ce)
		}
		_, ce = s(func(T) (T, T, T) { return T(math.Inf(1)), 0, 0 }, -1, 1, 0, o)
		var nonfinite *roots.NonFiniteValueError[T]
		if !errors.Is(ce, roots.ErrNonFiniteValue) || !errors.As(ce, &nonfinite) || nonfinite.X != -1 || !math.IsInf(float64(nonfinite.Value), 1) {
			t.Fatal(ce)
		}
		if i < 8 {
			o.MaxIter = 1
			f := func(x T) (T, T, T) { return T(x*x) - 2, 2 * x, 2 }
			_, ge = g[i](f, 0, 2, 1, o)
			_, ce = s(f, 0, 2, 1, o)
			if !errors.Is(ce, roots.ErrIterationLimit) || !reflect.DeepEqual(ge, ce) {
				t.Fatalf("limit: Go %v C %v", ge, ce)
			}
		}
		func() {
			defer func() {
				if v := recover(); v != "callback panic" {
					t.Fatalf("method %d panic: %v", i, v)
				}
			}()
			_, _ = s(func(T) (T, T, T) { panic("callback panic") }, -1, 1, 0, o)
		}()
	}
}

func TestAgreementF64(t *testing.T) {
	agreement(t, "problems.tsv", solvers([]func(func(float64) float64, float64, float64, roots.Options[float64]) (roots.Root[float64], error){Bisect, Brent, TOMS748, Chandrupatla, ITP, Ridders}, Newton, Halley, ExpandBracket))
}

func TestAgreementF32(t *testing.T) {
	agreement(t, "problems_f32.tsv", solvers([]func(func(float32) float32, float32, float32, roots.Options[float32]) (roots.Root[float32], error){BisectF32, BrentF32, TOMS748F32, ChandrupatlaF32, ITPF32, RiddersF32}, NewtonF32, HalleyF32, ExpandBracketF32))
}

func benchmark(b *testing.B, s func(func(float64) float64, float64, float64, roots.Options[float64]) (roots.Root[float64], error)) {
	for b.Loop() {
		if _, e := s(func(x float64) float64 { return float64(x*x*x) - 2*x - 5 }, 2, 3, roots.DefaultOptions[float64]()); e != nil {
			b.Fatal(e)
		}
	}
}
func BenchmarkBrentGo(b *testing.B)   { benchmark(b, roots.Brent[float64]) }
func BenchmarkBrentCgo(b *testing.B)  { benchmark(b, Brent) }
func BenchmarkBisectGo(b *testing.B)  { benchmark(b, roots.Bisect[float64]) }
func BenchmarkBisectCgo(b *testing.B) { benchmark(b, Bisect) }

func reason(method int) string {
	if method == 6 || method == 7 {
		return "x0 must be finite and inside the bracket"
	}
	return "the bracket ends must be finite"
}
