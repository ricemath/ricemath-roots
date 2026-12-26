package roots

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

type polyRow struct {
	id           string
	coefficients []float64
	roots        [][2]float64
	kappa        []float64
	mult         []int
}

func polyRows(t *testing.T) []polyRow {
	t.Helper()
	text := repoFile(t, "tests/fixtures_polynomial/polynomial_roots.tsv")
	num := func(s string) float64 {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	var rows []polyRow
	header := false
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if !header {
			header = true
			continue
		}
		f := strings.Split(line, "\t")
		r := polyRow{id: f[0]}
		for _, s := range strings.Split(f[3], ",") {
			r.coefficients = append(r.coefficients, num(s))
		}
		for _, s := range strings.Split(f[4], ";") {
			re, im, _ := strings.Cut(s, ":")
			r.roots = append(r.roots, [2]float64{num(re), num(im)})
		}
		for _, s := range strings.Split(f[5], ";") {
			r.kappa = append(r.kappa, num(s))
		}
		for _, s := range strings.Split(f[6], ";") {
			r.mult = append(r.mult, int(num(s)))
		}
		rows = append(rows, r)
	}
	return rows
}

func polySolve(c []float64, opts Options[float64]) ([]Complex[float64], error) {
	n := len(c) - 1
	roots := make([]Complex[float64], n)
	work := make([]float64, PolynomialRootsWorkLen(n))
	_, err := PolynomialRoots(c, roots, work, opts)
	return roots, err
}

func polyTolerance(r *polyRow, k int) float64 {
	n := float64(len(r.coefficients) - 1)
	size := math.Hypot(r.roots[k][0], r.roots[k][1])
	return 16*math.Pow(4*n*epsilon[float64]()*r.kappa[k], 1/float64(r.mult[k])) + 4*epsilon[float64]()*size
}

// polyDistances matches each oracle root to the nearest unused computed root.
func polyDistances(r *polyRow, got []Complex[float64]) []float64 {
	used := make([]bool, len(got))
	out := make([]float64, len(r.roots))
	for i, want := range r.roots {
		best, bd := -1, math.Inf(1)
		for j, z := range got {
			if d := math.Hypot(z.Re-want[0], z.Im-want[1]); !used[j] && d < bd {
				best, bd = j, d
			}
		}
		used[best] = true
		out[i] = bd
	}
	return out
}

func TestPolynomialRootsMatchTheFixture(t *testing.T) {
	for _, row := range polyRows(t) {
		got, err := polySolve(row.coefficients, DefaultOptions[float64]())
		if err != nil {
			t.Fatalf("%s: %v", row.id, err)
		}
		for k, d := range polyDistances(&row, got) {
			if tol := polyTolerance(&row, k); d > tol {
				t.Errorf("%s root %d: distance %e > %e", row.id, k, d, tol)
			}
		}
		again, aerr := polySolve(row.coefficients, DefaultOptions[float64]())
		if aerr != nil {
			t.Fatalf("%s: %v", row.id, aerr)
		}
		for i := range got {
			if got[i] != again[i] {
				t.Errorf("%s: not repeatable", row.id)
			}
		}
		for _, z := range got {
			if z.Im <= 0 {
				continue
			}
			found := false
			for _, w := range got {
				found = found || (w.Re == z.Re && w.Im == -z.Im)
			}
			if !found {
				t.Errorf("%s: no exact conjugate of %v", row.id, z)
			}
		}
	}
}

func TestPolynomialRootErrorsBoundTheDistance(t *testing.T) {
	for _, row := range polyRows(t) {
		if !strings.HasPrefix(row.id, "random.") {
			continue
		}
		got, gerr := polySolve(row.coefficients, DefaultOptions[float64]())
		if gerr != nil {
			t.Fatalf("%s: %v", row.id, gerr)
		}
		errs := make([]float64, len(got))
		if err := PolynomialRootErrors(row.coefficients, got, errs); err != nil {
			t.Fatal(err)
		}
		slack := 0.0
		for k := range row.roots {
			slack = math.Max(slack, polyTolerance(&row, k))
		}
		for i, z := range got {
			nearest := math.Inf(1)
			for _, r := range row.roots {
				nearest = math.Min(nearest, math.Hypot(z.Re-r[0], z.Im-r[1]))
			}
			if nearest > errs[i]+slack {
				t.Errorf("%s: %e > %e", row.id, nearest, errs[i])
			}
		}
	}
}

func TestQuadraticAndCubicMatchTheFixture(t *testing.T) {
	for _, row := range polyRows(t) {
		if row.id != "random.02" && row.id != "random.03" {
			continue
		}
		c := row.coefficients
		var s SmallRoots[float64]
		var err error
		if len(c) == 3 {
			s, err = QuadraticRoots(c[2], c[1], c[0])
		} else {
			s, err = CubicRoots(c[3], c[2], c[1], c[0])
		}
		if err != nil {
			t.Fatal(err)
		}
		got := make([]Complex[float64], len(s.Re))
		for i := range got {
			got[i] = Complex[float64]{s.Re[i], s.Im[i]}
		}
		for k, d := range polyDistances(&row, got) {
			if d > polyTolerance(&row, k) {
				t.Errorf("%s root %d: %e", row.id, k, d)
			}
		}
	}
}

func TestQuadraticHasNoCancellationAndNoOverflow(t *testing.T) {
	q, err := QuadraticRoots(1.0, 1e8, 1.0)
	if err != nil || math.Abs(q.Re[0]*q.Re[1]-1) > 4*epsilon[float64]() {
		t.Fatalf("%v %v", q, err)
	}
	small, err := QuadraticRoots(1.0, 1, 1)
	if err != nil {
		t.Fatal(err)
	}
	big := math.Ldexp(1, 1000)
	scaled, err := QuadraticRoots(big, big, big)
	if err != nil {
		t.Fatal(err)
	}
	if small.Re[0] != scaled.Re[0] || small.Im[0] != scaled.Im[0] {
		t.Errorf("scaled %v, want %v", scaled, small)
	}
	f, err := QuadraticRoots[float32](1, -3, 2)
	if err != nil {
		t.Fatal(err)
	}
	if f.Re[0] != 1 || f.Re[1] != 2 {
		t.Errorf("float32 roots %v", f)
	}
}

func TestPolynomialInvalidInputs(t *testing.T) {
	o := DefaultOptions[float64]()
	roots := make([]Complex[float64], 2)
	work := make([]float64, 9)
	_, e1 := QuadraticRoots(0.0, 1, 1)
	_, e2 := QuadraticRoots(1.0, math.NaN(), 1)
	_, e3 := CubicRoots(0.0, 1, 1, 1)
	_, e4 := PolynomialRoots([]float64{1}, roots, work, o)
	_, e5 := PolynomialRoots([]float64{1, 0, 0}, roots, work, o)
	_, e6 := PolynomialRoots([]float64{1, math.NaN(), 1}, roots, work, o)
	_, e7 := PolynomialRoots([]float64{1, 1, 1}, roots[:1], work, o)
	_, e8 := PolynomialRoots([]float64{1, 1, 1}, roots, work[:8], o)
	none := o
	none.MaxIter = 0
	_, e9 := PolynomialRoots([]float64{1, 1, 1}, roots, work, none)
	e10 := PolynomialRootErrors([]float64{1, 1, 1}, roots, make([]float64, 1))
	for i, e := range []error{e1, e2, e3, e4, e5, e6, e7, e8, e9, e10} {
		if !errors.Is(e, ErrInvalidInput) {
			t.Errorf("case %d: got %v", i+1, e)
		}
	}
}

func TestPolynomialIterationLimit(t *testing.T) {
	for _, row := range polyRows(t) {
		if row.id != "wilkinson.20" {
			continue
		}
		o := DefaultOptions[float64]()
		o.MaxIter = 1
		_, err := polySolve(row.coefficients, o)
		var lim *IterationLimitError[float64]
		if !errors.As(err, &lim) || lim.Iterations != 1 {
			t.Errorf("got %v", err)
		}
	}
}

func TestPolynomialRootsFloat32(t *testing.T) {
	roots := make([]Complex[float32], 2)
	work := make([]float32, PolynomialRootsWorkLen(2))
	if _, err := PolynomialRoots([]float32{2, -3, 1}, roots, work, DefaultOptions[float32]()); err != nil {
		t.Fatal(err)
	}
	lo, hi := roots[0].Re, roots[1].Re
	if lo > hi {
		lo, hi = hi, lo
	}
	if math.Abs(float64(lo-1)) > 1e-5 || math.Abs(float64(hi-2)) > 1e-5 {
		t.Errorf("roots %v", roots)
	}
}

func ExamplePolynomialRoots() {
	// docs:start
	// x^2 - 3x + 2 = 0, then x^2 + 2x + 5 = 0 (constant term first).
	q, err := QuadraticRoots(1.0, -3.0, 2.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("%.1f %.1f\n", q.Re[0], q.Re[1])
	c := []float64{5, 2, 1}
	z := make([]Complex[float64], len(c)-1)
	work := make([]float64, PolynomialRootsWorkLen(len(c)-1))
	if _, err := PolynomialRoots(c, z, work, DefaultOptions[float64]()); err != nil {
		fmt.Println("error:", err)
		return
	}
	for _, r := range z {
		fmt.Printf("%.6f %+.6fi\n", r.Re, r.Im)
	}
	// docs:end

	// Output:
	// 1.0 2.0
	// -1.000000 +2.000000i
	// -1.000000 -2.000000i
}

// Given docs/go.md, Then its polynomial example is the marked part of this file and shows the output.
func TestPolynomialDocExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := readText(t, "polynomial_test.go")
	code := marked(src)
	if len(code) != 1 {
		t.Fatalf("want 1 marked part, got %d", len(code))
	}
	code[0] = strings.NewReplacer("QuadraticRoots(", "roots.QuadraticRoots(",
		"PolynomialRootsWorkLen(", "roots.PolynomialRootsWorkLen(",
		"Complex[", "roots.Complex[", "PolynomialRoots(c", "roots.PolynomialRoots(c",
		"DefaultOptions[", "roots.DefaultOptions[").Replace(code[0])
	if !strings.Contains(doc, "```go\n"+code[0]+"\n```") {
		t.Fatalf("docs/go.md does not hold the code of ExamplePolynomialRoots:\n%s", code[0])
	}
	want := "```text\n" + strings.Join(outputOf(src, "ExamplePolynomialRoots"), "\n") + "\n```"
	if !strings.Contains(doc, want) {
		t.Fatalf("docs/go.md does not hold the output %q", want)
	}
}
