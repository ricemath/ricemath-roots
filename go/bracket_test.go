package roots

import (
	"errors"
	"math"
	"os"
	"reflect"
	"strings"
	"testing"
)

func expansionReplay[T Float](t *testing.T, want int, baseline uint64) {
	t.Helper()
	const maxSteps = 60
	var evaluations uint64
	r := replay(t, func(c caseT[T], p *probe[T], o Options[T]) (Root[T], bool, error) {
		root := T(c.row.root)
		left, right := root-c.a, c.b-root
		d := left
		if right < d {
			d = right
		}
		if !isFinite(d) || d <= 0 {
			return Root[T]{}, false, nil
		}
		centre := root - d/4
		if left < right {
			centre = root + d/4
		}
		a, b := centre-d/64, centre+d/64
		fa, fb := p.value(a), p.value(b)
		if a == b || fa == 0 || fb == 0 || oppositeSigns(fa, fb) || (float64(a) <= c.row.root && c.row.root <= float64(b)) {
			return Root[T]{}, false, nil
		}
		bracket, e := ExpandBracket(p.f, a, b, 2, maxSteps)
		if e != nil {
			return Root[T]{}, true, e
		}
		if bracket.Lo < c.a || bracket.Hi > c.b || bracket.Evaluations > 2+2*maxSteps ||
			!(bracket.FLo == 0 || bracket.FHi == 0 || oppositeSigns(bracket.FLo, bracket.FHi)) ||
			bracket.FLo != p.value(bracket.Lo) || bracket.FHi != p.value(bracket.Hi) ||
			float64(bracket.Lo) > c.row.root || float64(bracket.Hi) < c.row.root {
			t.Fatalf("%s: bracket %+v", c.row.id, bracket)
		}
		evaluations += uint64(bracket.Evaluations)
		r, e := Bisect(p.f, bracket.Lo, bracket.Hi, o)
		r.Evaluations += bracket.Evaluations
		return r, true, e
	}, func(c caseT[T]) uint32 { return 2 + 2*maxSteps + bisectionBound(c) })
	if r.rows+r.skipped != want || evaluations >= baseline {
		t.Fatalf("report %+v; expansion %d", r, evaluations)
	}
	t.Logf("report %+v; expansion %d", r, evaluations)
}
func TestExpandReplayF64(t *testing.T) { expansionReplay[float64](t, 204, 9492) }
func TestExpandReplayF32(t *testing.T) { expansionReplay[float32](t, 193, 6156) }
func TestExpandFixedCentreStepsAndReversedEnds(t *testing.T) {
	var points []float64
	b, e := ExpandBracket(func(x float64) float64 { points = append(points, x); return x - 3.5 }, 2, 0, 2, 2)
	if e != nil || !reflect.DeepEqual(points, []float64{0, 2, -1, 3, -3, 5}) || b != (Bracket[float64]{Lo: -3, Hi: 5, FLo: -6.5, FHi: 1.5, Evaluations: 6}) {
		t.Fatal(b, e, points)
	}
	b32, e := ExpandBracket(func(x float32) float32 { return x - 3.5 }, 0, 2, 2, 2)
	if e != nil || b32.Lo != -3 || b32.Hi != 5 || b32.Evaluations != 6 {
		t.Fatal(b32, e)
	}
}
func TestExpandNoSignChangeReportsLastInterval(t *testing.T) {
	calls := 0
	_, e := ExpandBracket(func(x float64) float64 { calls++; return float64(x*x) + 1 }, 0, 2, 2, 3)
	var got *NoSignChangeError[float64]
	if !errors.As(e, &got) || *got != (NoSignChangeError[float64]{Lo: -7, Hi: 9, FLo: 50, FHi: 82}) || calls != 8 {
		t.Fatal(got, e, calls)
	}
	_, e = ExpandBracket(func(float64) float64 { return 1 }, 1, 1, 2, 0)
	wantNoSignChange(t, e, 1.0, 1.0, 1.0, 1.0)
}
func TestExpandInvalidInputDoesNotEvaluate(t *testing.T) {
	f := func(float64) float64 { t.Fatal("invalid input evaluated"); return 0 }
	for _, factor := range []float64{0, 1, -2, math.NaN(), math.Inf(1)} {
		_, e := ExpandBracket(f, 0, 1, factor, 2)
		wantInvalid(t, e)
		var got *InvalidInputError
		if !errors.As(e, &got) || got.Reason != "factor must be finite and greater than one" {
			t.Fatal(e)
		}
	}
	for _, ends := range [][2]float64{{math.NaN(), 1}, {0, math.Inf(1)}, {math.Inf(-1), 1}} {
		_, e := ExpandBracket(f, ends[0], ends[1], 2, 2)
		wantInvalid(t, e)
	}
}
func TestExpandInitialZerosNonfiniteAndOverflow(t *testing.T) {
	for _, c := range [][3]float64{{0, 2, 1}, {-2, 0, 2}, {0, 0, 1}} {
		b, e := ExpandBracket(func(x float64) float64 { return x }, c[0], c[1], 2, 0)
		if e != nil || b != (Bracket[float64]{Evaluations: uint32(c[2])}) {
			t.Fatal(b, e)
		}
	}
	b, e := ExpandBracket(func(x float64) float64 { return x }, -1, 1, 2, 0)
	if e != nil || b.Lo != -1 || b.Hi != 1 || b.Evaluations != 2 {
		t.Fatal(b, e)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, e = ExpandBracket(func(float64) float64 { return bad }, 0, 2, 2, 1)
		wantNonFinite(t, e, 0, bad)
	}
	for _, bad := range []float64{-1, 2, 3} {
		_, e = ExpandBracket(func(x float64) float64 {
			if x == bad {
				return math.NaN()
			}
			return 1
		}, 0, 2, 2, 1)
		wantNonFinite(t, e, bad, math.NaN())
	}
	calls := 0
	_, e = ExpandBracket(func(float64) float64 { calls++; return 1 }, -math.MaxFloat64, math.MaxFloat64, 2, 1)
	if !errors.Is(e, ErrInvalidInput) || calls != 2 {
		t.Fatal(e, calls)
	}
}
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	data, e := os.ReadFile("../src/lib.rs")
	if e != nil {
		t.Fatal(e)
	}
	ports := map[string]any{"bisect": Bisect[float64], "brent": Brent[float64], "chandrupatla": Chandrupatla[float64], "ridders": Ridders[float64], "itp": ITP[float64], "toms748": TOMS748[float64], "newton": Newton[float64], "halley": Halley[float64], "expand_bracket": ExpandBracket[float64]}
	names := map[string]bool{}
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(strings.TrimSpace(line), "pub use ") {
			continue
		}
		tail := line[strings.LastIndex(line, "::")+2:]
		for _, name := range strings.FieldsFunc(tail, func(r rune) bool { return r == '{' || r == '}' || r == ',' || r == ';' || r == ' ' }) {
			if name != "" && name[0] >= 'a' && name[0] <= 'z' {
				names[name] = true
			}
		}
	}
	if len(names) != len(ports) {
		t.Fatalf("Rust functions %v; Go ports %v", names, ports)
	}
	for name := range names {
		if ports[name] == nil {
			t.Errorf("missing Go port: %s", name)
		}
	}
}
