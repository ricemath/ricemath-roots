package roots

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type sturmRow struct {
	id    string
	c     []int64
	count int
	roots []float64
	ivs   [][5]int64
	well  bool
}

func sturmRows(t *testing.T) []sturmRow {
	t.Helper()
	text, err := os.ReadFile("../tests/fixtures_sturm/sturm.tsv")
	if err != nil {
		t.Skip("fixture file not available outside the repository")
	}
	var rows []sturmRow
	header := true
	for _, l := range strings.Split(string(text), "\n") {
		if l == "" || strings.HasPrefix(l, "#") {
			continue
		}
		if header {
			header = false
			continue
		}
		f := strings.Split(l, "\t")
		r := sturmRow{id: f[0], well: f[6] == "1"}
		parseSturmFields(t, &r, f)
		rows = append(rows, r)
	}
	return rows
}

// parseSturmFields reads the coefficient, count, root and interval columns of a row.
func parseSturmFields(t *testing.T, r *sturmRow, f []string) {
	t.Helper()
	for _, x := range strings.Split(f[2], ",") {
		v, perr := strconv.ParseInt(x, 10, 64)
		if perr != nil {
			t.Fatalf("%s coefficient: %v", f[0], perr)
		}
		r.c = append(r.c, v)
	}
	var cerr error
	if r.count, cerr = strconv.Atoi(f[3]); cerr != nil {
		t.Fatalf("%s count: %v", f[0], cerr)
	}
	for _, x := range strings.Split(f[4], ";") {
		if x != "" {
			v, perr := strconv.ParseFloat(x, 64)
			if perr != nil {
				t.Fatalf("%s root: %v", f[0], perr)
			}
			r.roots = append(r.roots, v)
		}
	}
	for _, s := range strings.Split(f[5], ";") {
		ends, n, _ := strings.Cut(s, ":")
		a, b, _ := strings.Cut(ends, ",")
		an, ad, _ := strings.Cut(a, "/")
		bn, bd, _ := strings.Cut(b, "/")
		var iv [5]int64
		for i, x := range []string{an, ad, bn, bd, n} {
			var perr error
			if iv[i], perr = strconv.ParseInt(x, 10, 64); perr != nil {
				t.Fatalf("%s interval: %v", f[0], perr)
			}
		}
		r.ivs = append(r.ivs, iv)
	}
}

func TestSturmHandCounts(t *testing.T) {
	cases := []struct {
		name string
		f    func() (int, error)
		want int
	}{
		{"all", func() (int, error) { return CountRealRoots([]int64{-2, 0, 1}) }, 2},
		{"in", func() (int, error) { return CountRealRootsIn([]int64{-2, 0, 1}, 0, 1, 2, 1) }, 1},
		{"three", func() (int, error) { return CountRealRoots([]int64{1, -3, 0, 1}) }, 3},
		{"double", func() (int, error) { return CountRealRoots([]int64{2, -3, 0, 1}) }, 2},
		{"pos", func() (int, error) { return CountPositiveRoots([]int64{1, -3, 0, 1}) }, 2},
		{"neg", func() (int, error) { return CountNegativeRoots([]int64{1, -3, 0, 1}) }, 1},
		{"pos0", func() (int, error) { return CountPositiveRoots([]int64{0, -1, 0, 1}) }, 1},
		{"neg0", func() (int, error) { return CountNegativeRoots([]int64{0, -1, 0, 1}) }, 1},
		{"rat", func() (int, error) { return CountRealRootsRational([]int64{-1, 0, 1}, []int64{4, 1, 1}) }, 2},
		{"ratin", func() (int, error) {
			return CountRealRootsInRational([]int64{-1, 0, 1}, []int64{4, 1, 1}, 0, 1, 1, 1)
		}, 1},
	}
	for _, tc := range cases {
		n, err := tc.f()
		if err != nil || n != tc.want {
			t.Fatalf("%s: got %d, %v; want %d", tc.name, n, err, tc.want)
		}
	}
}

func TestSturmHandCases(t *testing.T) {
	if m, err := HasMultipleRoot([]int64{2, -3, 0, 1}); err != nil || !m {
		t.Fatal("x^3-3x+2 has a double root")
	}
	if m, err := HasMultipleRoot([]int64{1, -3, 0, 1}); err != nil || m {
		t.Fatal("x^3-3x+1 has no double root")
	}
	sf, d, err := SquareFreePart([]int64{2, -3, 0, 1})
	if err != nil || d != 2 || sf[0].Int64() != -2 || sf[1].Int64() != 1 || sf[2].Int64() != 1 {
		t.Fatalf("square free part %v %d %v", sf, d, err)
	}
	seq, err := SturmSequence([]int64{1, -3, 0, 1})
	if err != nil || len(seq) != 4 || seq[1][0].Int64() != -1 || seq[1][2].Int64() != 1 || seq[3][0].Sign() <= 0 {
		t.Fatalf("sturm sequence %v %v", seq, err)
	}
	if b, err := RootBound([]int64{1, -3, 0, 1}); err != nil || b != 4 {
		t.Fatalf("bound %v %v", b, err)
	}
}

func TestSturmHandBounds(t *testing.T) {
	if SignChanges([]int64{1, -3, 0, 1}) != 2 || SignChanges(nil) != 0 {
		t.Fatal("sign changes")
	}
}

func TestSturmHandRealRoots(t *testing.T) {
	rr, err := RealRoots([]int64{-3, 10, -9, 2})
	if err != nil || len(rr) != 3 || rr[0].Root != 0.5 || rr[1].Root != 1 || rr[2].Root != 3 {
		t.Fatalf("real roots %v %v", rr, err)
	}
}

func TestSturmFixtureCounts(t *testing.T) {
	rows := sturmRows(t)
	if len(rows) != 100 {
		t.Fatalf("%d rows", len(rows))
	}
	exact := 0
	for _, r := range rows {
		n, err := CountRealRoots(r.c)
		switch {
		case err == nil && n == r.count:
			exact++
		case errors.Is(err, ErrOverflow):
		default:
			t.Fatalf("%s: %d, %v", r.id, n, err)
		}
		for _, iv := range r.ivs {
			n, err := CountRealRootsIn(r.c, iv[0], iv[1], iv[2], iv[3])
			if err == nil && int64(n) != iv[4] || err != nil && !errors.Is(err, ErrOverflow) {
				t.Fatalf("%s %v: %d, %v", r.id, iv, n, err)
			}
		}
	}
	if exact < 80 {
		t.Fatalf("only %d exact counts", exact)
	}
}

func checkIntervals(t *testing.T, r *sturmRow, iv []Interval) {
	t.Helper()
	for k, v := range iv {
		inside := 0
		for _, x := range r.roots {
			if (v.Lo < x && x <= v.Hi) || (v.Lo == v.Hi && x == v.Lo) {
				inside++
			}
		}
		if inside != 1 || k > 0 && iv[k-1].Hi > v.Lo {
			t.Fatalf("%s interval %d", r.id, k)
		}
	}
}

func checkRefined(t *testing.T, r *sturmRow, out []RefinedRoot) {
	t.Helper()
	for k, x := range r.roots {
		sep := math.MaxFloat64
		for _, y := range r.roots {
			if y != x {
				sep = math.Min(sep, math.Abs(y-x))
			}
		}
		if !r.well || sep < 1 {
			continue
		}
		ulp := math.Max(0x1p-52*math.Max(math.Abs(x), math.SmallestNonzeroFloat64), 1e-300)
		if math.Abs(out[k].Root-x) > 4*ulp {
			t.Fatalf("%s root %d: %v vs %v", r.id, k, out[k].Root, x)
		}
	}
}

func TestSturmFixtureIsolationAndRefinement(t *testing.T) {
	done := 0
	for _, r := range sturmRows(t) {
		iv, err := IsolateRealRoots(r.c)
		if errors.Is(err, ErrOverflow) {
			continue
		}
		if err != nil || len(iv) != r.count {
			t.Fatalf("%s: %d intervals, %v", r.id, len(iv), err)
		}
		done++
		checkIntervals(t, &r, iv)
		out, err := RealRoots(r.c)
		if err != nil || len(out) != len(iv) {
			t.Fatalf("%s: %v", r.id, err)
		}
		checkRefined(t, &r, out)
	}
	if done < 50 {
		t.Fatalf("only %d rows isolated", done)
	}
}

func TestSturmRefineTolerance(t *testing.T) {
	c := []int64{-2, 0, 1}
	iv, err := IsolateRealRoots(c)
	if err != nil {
		t.Fatal(err)
	}
	out, err := RefineRealRoots(c, iv, 1e-3)
	if err != nil || math.Abs(out[1].Root-math.Sqrt2) > 1e-3 || out[1].Width > 1e-3+4*0x1p-52 {
		t.Fatalf("%v %v", out, err)
	}
}

func TestSturmInvalidInputs(t *testing.T) {
	isBad := func(err error) bool { return errors.Is(err, ErrInvalidInput) }
	_, err := CountRealRoots(nil)
	if !isBad(err) {
		t.Fatal("empty polynomial")
	}
	_, err = CountRealRoots([]int64{0, 0, 0})
	if !isBad(err) {
		t.Fatal("zero polynomial")
	}
	_, err = CountRealRoots(make([]int64, 32))
	if !isBad(err) {
		t.Fatal("degree above 30")
	}
	_, err = CountRealRootsIn([]int64{-2, 0, 1}, 2, 1, 1, 1)
	if !isBad(err) {
		t.Fatal("a >= b")
	}
	_, err = CountRealRootsIn([]int64{-2, 0, 1}, 0, 0, 1, 1)
	if !isBad(err) {
		t.Fatal("zero denominator")
	}
	_, err = CountRealRootsRational([]int64{1, 1}, []int64{1})
	if !isBad(err) {
		t.Fatal("lengths")
	}
	_, err = RefineRealRoots([]int64{-2, 0, 1}, []Interval{{0, 2}}, -1)
	if !isBad(err) {
		t.Fatal("negative tolerance")
	}
	_, err = RefineRealRoots([]int64{-2, 0, 1}, []Interval{{2, 3}}, 0)
	if !isBad(err) {
		t.Fatal("no sign change")
	}
	if _, err = RootBound(nil); err == nil {
		t.Fatal("root bound of nothing")
	}
}

func TestSturmOverflowIsAnError(t *testing.T) {
	p := make([]int64, 31)
	p[30], p[0] = 1, -1
	_, err := CountRealRootsIn(p, 0, 1, math.MaxInt64, 1)
	var o *OverflowError
	if !errors.As(err, &o) || !errors.Is(err, ErrOverflow) {
		t.Fatalf("want overflow, got %v", err)
	}
}
