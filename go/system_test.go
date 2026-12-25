package roots

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

type sysCase struct{ x0, data, root []float64 }

func sysFloats(t *testing.T, s string) []float64 {
	t.Helper()
	var out []float64
	for _, tok := range strings.Split(s, ";") {
		if tok == "" || tok == "none" {
			continue
		}
		v, err := strconv.ParseFloat(tok, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

// sysData reads tests/systems_data/systems.tsv in place.
func sysData(t *testing.T, name string) sysCase {
	t.Helper()
	for _, line := range strings.Split(string(repoFile(t, "tests/systems_data/systems.tsv")), "\n") {
		c := strings.Split(line, "\t")
		if len(c) >= 5 && c[0] == name {
			return sysCase{sysFloats(t, c[2]), sysFloats(t, c[3]), sysFloats(t, c[4])}
		}
	}
	t.Fatalf("case %s not in the data file", name)
	return sysCase{}
}

func sysErr(a, b []float64) float64 {
	m := 0.0
	for i := range a {
		m = math.Max(m, math.Abs(a[i]-b[i]))
	}
	return m
}

func rosenbrockF(x, out []float64) bool {
	out[0] = 10 * (x[1] - x[0]*x[0])
	out[1] = 1 - x[0]
	return true
}

func rosenbrockJ(x, out []float64) bool {
	copy(out, []float64{-20 * x[0], 10, -1, 0})
	return true
}

func sq(v float64) float64 { return v * v }

func powellF(x, out []float64) bool {
	out[0] = x[0] + 10*x[1]
	out[1] = math.Sqrt(5) * (x[2] - x[3])
	out[2] = sq(x[1] - 2*x[2])
	out[3] = math.Sqrt(10) * sq(x[0] - x[3])
	return true
}

func boundaryF(x, out []float64) bool {
	const n = 10
	h := 1.0 / (n + 1.0)
	for i := range n {
		left, right := 0.0, 0.0
		if i > 0 {
			left = x[i-1]
		}
		if i+1 < n {
			right = x[i+1]
		}
		t := float64(i+1) * h
		w := x[i] + t + 1
		out[i] = 2*x[i] - left - right + h*h*w*w*w/2
	}
	return true
}

func boundaryJ(x, out []float64) bool {
	const n = 10
	h := 1.0 / (n + 1.0)
	clear(out)
	for i := range n {
		t := float64(i+1) * h
		w := x[i] + t + 1
		out[i*n+i] = 2 + 1.5*h*h*w*w
		if i > 0 {
			out[i*n+i-1] = -1
		}
		if i+1 < n {
			out[i*n+i+1] = -1
		}
	}
	return true
}

func circleF(x, out []float64) bool {
	out[0] = x[0]*x[0] + x[1]*x[1] - 4
	out[1] = x[0]*x[1] - 1
	return true
}

func circleJ(x, out []float64) bool {
	copy(out, []float64{2 * x[0], 2 * x[1], x[1], x[0]})
	return true
}

func linearF(c sysCase) func(x, out []float64) bool {
	return func(x, out []float64) bool {
		for i := range 4 {
			s := 0.0
			for j := range 4 {
				s += c.data[i*4+j] * x[j]
			}
			out[i] = s - c.data[16+i]
		}
		return true
	}
}

// Given a linear system and its exact Jacobian, When solved, Then one Newton step reaches the root.
func TestSystemLinearOneNewtonStep(t *testing.T) {
	c := sysData(t, "linear4")
	x := append([]float64(nil), c.x0...)
	r, err := SolveSystemWithJacobian(linearF(c), func(_, out []float64) bool { copy(out, c.data[:16]); return true }, x, DefaultSystemOptions[float64]())
	if err != nil {
		t.Fatal(err)
	}
	if r.Stop != SystemResidual || r.Iterations != 1 || r.Evaluations != 2 || r.JacobianEvaluations != 1 {
		t.Fatalf("%+v", r)
	}
	if sysErr(x, c.root) > 1e-13 || r.Condition <= 1 || r.Condition >= 10 || sysErr(r.X, x) != 0 || len(r.F) != 4 {
		t.Fatalf("%v %v %v", x, c.root, r.Condition)
	}
}

// Given the same system with a difference Jacobian, Then the root agrees.
func TestSystemLinearDifferenceJacobian(t *testing.T) {
	c := sysData(t, "linear4")
	x := append([]float64(nil), c.x0...)
	r, err := SolveSystem(linearF(c), x, DefaultSystemOptions[float64]())
	if err != nil || r.Stop != SystemResidual || r.Iterations > 4 || sysErr(x, c.root) > 1e-9 {
		t.Fatalf("%v %+v %v", err, r, x)
	}
}

// Given Rosenbrock and the circle and hyperbola, Then both Jacobians reach the oracle root.
func TestSystemSmallProblems(t *testing.T) {
	for _, tc := range []struct {
		name string
		f, j func(x, out []float64) bool
	}{{"rosenbrock", rosenbrockF, rosenbrockJ}, {"circle_hyperbola", circleF, circleJ}} {
		c := sysData(t, tc.name)
		x := append([]float64(nil), c.x0...)
		y := append([]float64(nil), c.x0...)
		r1, e1 := SolveSystem(tc.f, x, DefaultSystemOptions[float64]())
		r2, e2 := SolveSystemWithJacobian(tc.f, tc.j, y, DefaultSystemOptions[float64]())
		if e1 != nil || e2 != nil || r1.Stop != SystemResidual || r2.Stop != SystemResidual {
			t.Fatalf("%s: %v %v %+v %+v", tc.name, e1, e2, r1, r2)
		}
		if sysErr(x, c.root) > 1e-9 || sysErr(y, c.root) > 1e-9 {
			t.Fatalf("%s: %v %v", tc.name, x, y)
		}
	}
}

// Given the Powell singular function, Then the run is slow and ends near 0.
func TestSystemPowellSingularIsSlow(t *testing.T) {
	c := sysData(t, "powell_singular")
	x := append([]float64(nil), c.x0...)
	o := DefaultSystemOptions[float64]()
	o.FTol = 1e-8
	r, err := SolveSystem(powellF, x, o)
	if err != nil || (r.Stop != SystemResidual && r.Stop != SystemStep) || r.Iterations <= 15 || sysErr(x, c.root) > 1e-2 {
		t.Fatalf("%v %+v %v", err, r, x)
	}
}

// Given the boundary value problem with 10 unknowns, Then both Jacobians give the oracle root.
func TestSystemBoundaryTen(t *testing.T) {
	c := sysData(t, "boundary10")
	x := append([]float64(nil), c.x0...)
	y := append([]float64(nil), c.x0...)
	r, err := SolveSystem(boundaryF, x, DefaultSystemOptions[float64]())
	ra, erra := SolveSystemWithJacobian(boundaryF, boundaryJ, y, DefaultSystemOptions[float64]())
	if err != nil || erra != nil || r.Stop != SystemResidual || ra.Stop != SystemResidual {
		t.Fatalf("%v %v %+v %+v", err, erra, r, ra)
	}
	if sysErr(x, c.root) > 1e-9 || sysErr(y, c.root) > 1e-9 || r.Evaluations <= ra.Evaluations {
		t.Fatalf("%v %v", x, y)
	}
	o := DefaultSystemOptions[float64]()
	o.MaxEvals = 11
	z := append([]float64(nil), c.x0...)
	rl, err := SolveSystem(boundaryF, z, o)
	if err != nil || rl.Stop != SystemEvaluationLimit || rl.Evaluations > 11 {
		t.Fatalf("%v %+v", err, rl)
	}
}

// Given F = x^2 + 1 (no root), Then the run ends with no progress.
func TestSystemWithoutRoot(t *testing.T) {
	c := sysData(t, "no_root")
	if len(c.root) != 0 {
		t.Fatal("root listed")
	}
	x := append([]float64(nil), c.x0...)
	r, err := SolveSystem(func(x, out []float64) bool { out[0] = x[0]*x[0] + 1; return true }, x, DefaultSystemOptions[float64]())
	if err != nil || r.Stop != SystemNoProgress || r.Residual < 1 {
		t.Fatalf("%v %+v", err, r)
	}
}

// Given a function that refuses x > 5, Then the refused step shrinks the region and sqrt(2) is found.
func TestSystemRefusedPoints(t *testing.T) {
	x := []float64{0.1}
	refused := 0
	r, err := SolveSystem(func(x, out []float64) bool {
		if x[0] > 5 {
			refused++
			return false
		}
		out[0] = x[0]*x[0] - 2
		return true
	}, x, DefaultSystemOptions[float64]())
	if err != nil || r.Stop != SystemResidual || math.Abs(x[0]-math.Sqrt2) > 1e-9 || refused == 0 {
		t.Fatalf("%v %+v %v", err, r, x)
	}
}

// Given float32, Then the same function works with a looser tolerance.
func TestSystemFloat32(t *testing.T) {
	x := []float32{2, 0.5}
	r, err := SolveSystem(func(x, out []float32) bool {
		out[0] = x[0]*x[0] + x[1]*x[1] - 4
		out[1] = x[0]*x[1] - 1
		return true
	}, x, DefaultSystemOptions[float32]())
	if err != nil || (r.Stop != SystemResidual && r.Stop != SystemStep) || math.Abs(float64(x[0])-1.9318517) > 1e-3 {
		t.Fatalf("%v %+v %v", err, r, x)
	}
}

// Given 50 unknowns, Then the largest size works: x_i^3 = i.
func TestSystemFiftyUnknowns(t *testing.T) {
	x := make([]float64, 50)
	for i := range x {
		x[i] = 1
	}
	r, err := SolveSystem(func(x, out []float64) bool {
		for i := range x {
			out[i] = x[i]*x[i]*x[i] - float64(i+1)
		}
		return true
	}, x, DefaultSystemOptions[float64]())
	if err != nil || r.Stop != SystemResidual || math.Abs(x[7]-2) > 1e-6 {
		t.Fatalf("%v %+v", err, r)
	}
}

// Given an invalid value for each limited argument, Then each gives InvalidInput.
func TestSystemInvalidInputs(t *testing.T) {
	id := func(x, out []float64) bool { copy(out, x); return true }
	def := DefaultSystemOptions[float64]
	bad := func(name string, x []float64, o SystemOptions[float64], f func(x, out []float64) bool) {
		_, err := SolveSystem(f, x, o)
		if !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s: %v", name, err)
		}
	}
	bad("empty", nil, def(), id)
	bad("51", make([]float64, 51), def(), id)
	bad("nan", []float64{math.NaN()}, def(), id)
	o := def()
	o.FTol = -1
	bad("ftol", []float64{1}, o, id)
	o = def()
	o.MaxEvals = 0
	bad("evals", []float64{1}, o, id)
	o = def()
	o.Scale = []float64{1, 1}
	bad("scale", []float64{1}, o, id)
	o = def()
	o.Step = []float64{-1}
	bad("step", []float64{1}, o, id)
	bad("refused", []float64{1}, def(), func(_, _ []float64) bool { return false })
	_, err := SolveSystem(func(_, out []float64) bool { out[0] = math.NaN(); return true }, []float64{1}, def())
	if !errors.Is(err, ErrNonFiniteValue) {
		t.Errorf("nan residual: %v", err)
	}
	if WorkLen(2) != 30 {
		t.Error("WorkLen")
	}
}

func ExampleSolveSystem() {
	// docs:start
	// x^2 + y^2 = 4 and x y = 1, from (2, 0.5).
	f := func(x, out []float64) bool {
		out[0] = x[0]*x[0] + x[1]*x[1] - 4
		out[1] = x[0]*x[1] - 1
		return true
	}
	x := []float64{2, 0.5}
	r, err := SolveSystem(f, x, DefaultSystemOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x %.8f y %.8f\n", r.X[0], r.X[1])
	fmt.Printf("stop %v\n", r.Stop)
	// docs:end
	// Output:
	// x 1.93185165 y 0.51763809
	// stop Residual
}

// Given docs/go.md, Then its systems example is the marked part of this file and shows the output.
func TestSystemDocExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := readText(t, "system_test.go")
	code := marked(src)
	// The page is for users of the package, so it names the package.
	if len(code) == 1 {
		code[0] = strings.NewReplacer("SolveSystem(", "roots.SolveSystem(",
			"DefaultSystemOptions[", "roots.DefaultSystemOptions[").Replace(code[0])
	}
	if len(code) != 1 || !strings.Contains(doc, "```go\n"+code[0]+"\n```") {
		t.Fatal("docs/go.md does not hold the code of ExampleSolveSystem")
	}
	want := "```text\n" + strings.Join(outputOf(src, "ExampleSolveSystem"), "\n") + "\n```"
	if !strings.Contains(doc, want) {
		t.Fatalf("docs/go.md does not hold the output %q", want)
	}
}
