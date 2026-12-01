package roots

import (
	"errors"
	"fmt"
	"math"
	"os"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-roots-rust/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	text, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version = "([^"]+)"`).FindSubmatch(text)
	if m == nil || string(m[1]) != Version {
		t.Fatalf("Cargo.toml version %q, Version %q", m, Version)
	}
}

func TestDefaultOptions(t *testing.T) {
	o := DefaultOptions[float64]()
	if o.Xtol != 2e-12 || o.Rtol != 4*0x1p-52 || o.MaxIter != 100 {
		t.Errorf("float64 defaults: %+v", o)
	}
	s := DefaultOptions[float32]()
	if s.Xtol != float32(2e-12) || s.Rtol != 4*0x1p-23 || s.MaxIter != 100 {
		t.Errorf("float32 defaults: %+v", s)
	}
}

func TestToleranceRule(t *testing.T) {
	o := DefaultOptions[float64]()
	if got := o.Tolerance(-2); got != 2e-12+8*0x1p-52 {
		t.Errorf("Tolerance(-2) = %v", got)
	}
	if !o.Converged(1, 1+1e-12, 1) || o.Converged(1+3e-12, 1, 1) {
		t.Error("Converged does not follow the rule")
	}
}

func TestValidateRejectsBadFields(t *testing.T) {
	good := DefaultOptions[float64]()
	if err := good.Validate(); err != nil {
		t.Fatalf("defaults: %v", err)
	}
	xtol := "xtol must be finite and at least 0"
	rtol := "rtol must be finite and at least 0"
	cases := []struct {
		o      Options[float64]
		reason string
	}{
		{Options[float64]{Xtol: math.NaN(), MaxIter: 1}, xtol},
		{Options[float64]{Xtol: math.Inf(1), MaxIter: 1}, xtol},
		{Options[float64]{Rtol: -1, MaxIter: 1}, rtol},
		{Options[float64]{}, "max_iter must be at least 1"},
	}
	for _, c := range cases {
		var e *InvalidInputError
		if err := c.o.Validate(); !errors.As(err, &e) || e.Reason != c.reason {
			t.Errorf("%+v: got %v, want %q", c.o, err, c.reason)
		}
	}
}

// checkKind wraps err and checks that it matches its own sentinel only and its own type.
func checkKind[E error](t *testing.T, err E, sentinel error) {
	t.Helper()
	wrapped := fmt.Errorf("solver: %w", err)
	for _, s := range []error{ErrNoSignChange, ErrNonFiniteValue, ErrInvalidInput, ErrIterationLimit} {
		if errors.Is(wrapped, s) != errors.Is(s, sentinel) {
			t.Errorf("errors.Is(%v, %v) is wrong", wrapped, s)
		}
	}
	var got E
	if !errors.As(wrapped, &got) || any(got) != any(err) {
		t.Errorf("errors.As(%v) did not give the error", wrapped)
	}
}

func TestErrors(t *testing.T) {
	checkKind(t, &NoSignChangeError[float64]{-1, 1, 2, 3}, ErrNoSignChange)
	checkKind(t, &NonFiniteValueError[float32]{1, 2}, ErrNonFiniteValue)
	checkKind(t, &InvalidInputError{"x"}, ErrInvalidInput)
	checkKind(t, &IterationLimitError[float64]{Best: 1}, ErrIterationLimit)
}

func TestErrorTexts(t *testing.T) {
	cases := []struct {
		err  error
		want string
	}{
		{&InvalidInputError{"x"}, "invalid input: x"},
		{&NoSignChangeError[float64]{-1, 1, 2, 3}, "no sign change in the bracket [-1, 1]: f(lo) = 2, f(hi) = 3"},
		{&NonFiniteValueError[float64]{0.5, math.Inf(1)}, "the function returned inf at x = 0.5"},
		{&NonFiniteValueError[float64]{1e21, math.Inf(-1)}, "the function returned -inf at x = 1000000000000000000000"},
		{&NonFiniteValueError[float32]{0.1, float32(math.NaN())}, "the function returned NaN at x = 0.1"},
		{
			&IterationLimitError[float64]{Best: 1.5, Bracket: [2]float64{1, 2}, Iterations: 7, Evaluations: 9},
			"iteration limit reached after 7 iterations: best estimate 1.5 in [1, 2]",
		},
	}
	for _, c := range cases {
		if got := c.err.Error(); got != c.want {
			t.Errorf("got %q, want %q", got, c.want)
		}
	}
}

func TestStopString(t *testing.T) {
	for stop, want := range map[Stop]string{
		StopExactZero: "ExactZero", StopTolerance: "Tolerance", StopNoProgress: "NoProgress", 0: "Stop(0)",
	} {
		if got := stop.String(); got != want {
			t.Errorf("Stop(%d).String() = %q, want %q", int(stop), got, want)
		}
	}
	if StopExactZero != 1 || StopTolerance != 2 || StopNoProgress != 3 {
		t.Error("the Stop values differ from the C header")
	}
}

func TestFixtureReader(t *testing.T) {
	for name, rows := range map[string]int{"problems.tsv": 204, "problems_f32.tsv": 193} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != rows || len(table.Columns) != 11 {
			t.Fatalf("%s: %d rows of %d columns", name, len(table.Rows), len(table.Columns))
		}
		if table.Col("halfwidth") != 10 || table.Col("absent") != -1 {
			t.Errorf("%s: Col is wrong", name)
		}
		first := table.Rows[0]
		root, ok, err := fixture.Float(first[table.Col("root")])
		if first[table.Col("id")] != "original.01.00" || root != 1 || !ok || err != nil {
			t.Errorf("%s: first row %q", name, first)
		}
	}
}

func TestFixtureFields(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Error(`Float("-") must give no value and no error`)
	}
	if _, ok, err := fixture.Float("bad"); ok || err == nil {
		t.Error(`Float("bad") must fail`)
	}
	if v, err := fixture.Floats("-"); len(v) != 0 || err != nil {
		t.Error(`Floats("-") must give none`)
	}
	if v, err := fixture.Floats("1,-2.5"); err != nil || len(v) != 2 || v[0] != 1 || v[1] != -2.5 {
		t.Errorf(`Floats("1,-2.5") = %v, %v`, v, err)
	}
	if _, err := fixture.Floats("1,-"); err == nil {
		t.Error("a missing value inside a list must fail")
	}
	path := t.TempDir() + "/bad.tsv"
	if err := os.WriteFile(path, []byte("# h\na\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(path); err == nil {
		t.Error("a row with another field count must be refused")
	}
}
