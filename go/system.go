package roots

import "math"

// MaxUnknowns is the largest number of unknowns of a system.
const MaxUnknowns = 50

// WorkLen is the length of the work memory for n unknowns: 2 n^2 + 11 n. The Go functions
// allocate it themselves; the function is here for parity with the other languages.
func WorkLen(n int) int { return 2*n*n + 11*n }

// SystemStop says why a run ended without an error.
type SystemStop int

// The values of SystemStop.
const (
	// SystemResidual: max|F_i| <= FTol.
	SystemResidual SystemStop = iota
	// SystemStep: the step is at or below XTol and max|F_i| is small.
	SystemStep
	// SystemNoProgress: the point may be a local minimum of |F| and no root.
	SystemNoProgress
	// SystemEvaluationLimit: the limit of calls of f was reached.
	SystemEvaluationLimit
)

// String gives the name of the stop reason.
func (s SystemStop) String() string {
	switch s {
	case SystemResidual:
		return "Residual"
	case SystemStep:
		return "Step"
	case SystemNoProgress:
		return "NoProgress"
	case SystemEvaluationLimit:
		return "EvaluationLimit"
	}
	return "unknown"
}

// SystemOptions holds the settings of the system solvers. Scale and Step are nil or hold n
// finite values above 0.
type SystemOptions[T Float] struct {
	FTol, XTol T
	MaxEvals   uint32
	Scale      []T
	Step       []T
}

// DefaultSystemOptions gives FTol = max(1e-10, 32 eps), XTol = 8 eps and MaxEvals = 10000.
func DefaultSystemOptions[T Float]() SystemOptions[T] {
	eps := epsilon[T]()
	return SystemOptions[T]{FTol: max(T(1e-10), T(32*eps)), XTol: T(8 * eps), MaxEvals: 10000}
}

// SystemRoot is the result of a run. X is the root estimate and F the residual there.
type SystemRoot[T Float] struct {
	Stop                    SystemStop
	Residual                T
	Iterations, Evaluations uint32
	JacobianEvaluations     uint32
	Condition               T
	X, F                    []T
}

type sysWork[T Float] struct {
	fv, fnw, xn, p, pn, g, t, jp, beta, rd, sc, jac, qr []T
}

func carve[T Float](n int) *sysWork[T] {
	w := make([]T, WorkLen(n))
	cut := func(k int) []T {
		s := w[:k:k]
		w = w[k:]
		return s
	}
	ws := &sysWork[T]{}
	for _, p := range []*[]T{&ws.fv, &ws.fnw, &ws.xn, &ws.p, &ws.pn, &ws.g, &ws.t, &ws.jp, &ws.beta, &ws.rd, &ws.sc} {
		*p = cut(n)
	}
	ws.jac = cut(n * n)
	ws.qr = cut(n * n)
	return ws
}

type evalKind int

const (
	evalGood evalKind = iota
	evalRefused
	evalNonFinite
)

func sysCall[T Float](f func(x, out []T) bool, x, out []T, evals *uint32) (kind evalKind, badX, badV T) {
	*evals++
	if !f(x, out) {
		return evalRefused, 0, 0
	}
	for i, v := range out {
		if !isFinite(v) {
			return evalNonFinite, x[i], v
		}
	}
	return evalGood, 0, 0
}

func sysDot[T Float](a, b []T) T {
	var s T
	for i := range a {
		s += T(a[i] * b[i])
	}
	return s
}

func sysMaxAbs[T Float](a []T) T {
	var m T
	for _, v := range a {
		if abs(v) > m {
			m = abs(v)
		}
	}
	return m
}

func sysValidate[T Float](x []T, o SystemOptions[T]) error {
	n := len(x)
	if n == 0 || n > MaxUnknowns {
		return &InvalidInputError{Reason: "the number of unknowns must be 1 to 50"}
	}
	for _, v := range x {
		if !isFinite(v) {
			return &InvalidInputError{Reason: "the start point is not finite"}
		}
	}
	tolOK := func(v T) bool { return isFinite(v) && v >= 0 }
	if !tolOK(o.FTol) || !tolOK(o.XTol) {
		return &InvalidInputError{Reason: "f_tol and x_tol must be finite and at least 0"}
	}
	if o.MaxEvals == 0 {
		return &InvalidInputError{Reason: "max_evals must be at least 1"}
	}
	check := func(s []T, reason string) error {
		if s == nil {
			return nil
		}
		bad := len(s) != n
		for _, v := range s {
			if !isFinite(v) || v <= 0 {
				bad = true
			}
		}
		if bad {
			return &InvalidInputError{Reason: reason}
		}
		return nil
	}
	if err := check(o.Scale, "scale needs n finite values above 0"); err != nil {
		return err
	}
	return check(o.Step, "step needs n finite values above 0")
}

// factor does Householder QR with column pivoting of ws.qr (a copy of J).
func factor[T Float](ws *sysWork[T], n int, perm []int) (singular bool, cond T) {
	copy(ws.qr, ws.jac)
	for k := range n {
		perm[k] = k
	}
	for k := range n {
		best, bestSq := k, T(-1)
		for j := k; j < n; j++ {
			var s T
			for i := k; i < n; i++ {
				s += T(ws.qr[i*n+j] * ws.qr[i*n+j])
			}
			if s > bestSq {
				bestSq, best = s, j
			}
		}
		if best != k {
			for i := range n {
				ws.qr[i*n+k], ws.qr[i*n+best] = ws.qr[i*n+best], ws.qr[i*n+k]
			}
			perm[k], perm[best] = perm[best], perm[k]
		}
		norm := sqrt(bestSq)
		if math.IsNaN(float64(norm)) || norm <= 0 {
			ws.rd[k], ws.beta[k] = 0, 0
			continue
		}
		x0 := ws.qr[k*n+k]
		alpha := norm
		if x0 > 0 {
			alpha = -norm
		}
		ws.qr[k*n+k] = x0 - alpha
		ws.rd[k] = alpha
		ws.beta[k] = 1 / T(norm*(norm+abs(x0)))
		for j := k + 1; j < n; j++ {
			var s T
			for i := k; i < n; i++ {
				s += T(ws.qr[i*n+k] * ws.qr[i*n+j])
			}
			s = T(s * ws.beta[k])
			for i := k; i < n; i++ {
				ws.qr[i*n+j] -= T(s * ws.qr[i*n+k])
			}
		}
	}
	big, small := abs(ws.rd[0]), abs(ws.rd[n-1])
	singular = math.IsNaN(float64(small)) || small <= T(T(float64(n))*epsilon[T]())*big
	if singular {
		return true, T(math.Inf(1))
	}
	return false, big / small
}

// newtonStep solves J pn = -F with the factors of factor.
func newtonStep[T Float](ws *sysWork[T], n int, perm []int) {
	for i := range n {
		ws.t[i] = -ws.fv[i]
	}
	for k := range n {
		var s T
		for i := k; i < n; i++ {
			s += T(ws.qr[i*n+k] * ws.t[i])
		}
		s = T(s * ws.beta[k])
		for i := k; i < n; i++ {
			ws.t[i] -= T(s * ws.qr[i*n+k])
		}
	}
	for k := n - 1; k >= 0; k-- {
		s := ws.t[k]
		for j := k + 1; j < n; j++ {
			s -= T(ws.qr[k*n+j] * ws.t[j])
		}
		ws.t[k] = s / ws.rd[k]
	}
	for k := range n {
		ws.pn[perm[k]] = ws.t[k]
	}
}

// dogleg fills ws.p with the dogleg step of trust radius d. gg = |g|^2, tt = |J g|^2.
func dogleg[T Float](ws *sysWork[T], newton bool, d, gg, tt T) {
	pnn := sqrt(sysDot(ws.pn, ws.pn))
	if newton && pnn <= d {
		copy(ws.p, ws.pn)
		return
	}
	gnorm := sqrt(gg)
	alpha := gg / tt
	cauchyLen := T(alpha * gnorm)
	if !isFinite(cauchyLen) || cauchyLen >= d {
		c := d / gnorm
		for i := range ws.p {
			ws.p[i] = T(-c * ws.g[i])
		}
		return
	}
	for i := range ws.p {
		ws.p[i] = T(-alpha * ws.g[i])
	}
	if !newton {
		return
	}
	for i := range ws.t {
		ws.t[i] = ws.pn[i] - ws.p[i]
	}
	a := sysDot(ws.t, ws.t)
	b := sysDot(ws.p, ws.t)
	c := sysDot(ws.p, ws.p) - T(d*d)
	disc := sqrt(max(T(T(b*b)-T(a*c)), 0))
	var t T
	if b > 0 {
		t = -c / (b + disc)
	} else {
		t = (disc - b) / a
	}
	t = min(max(t, 0), 1)
	for i := range ws.p {
		ws.p[i] += T(t * ws.t[i])
	}
}

type sysCounts struct{ evals, jevals, iters uint32 }

func fdJacobian[T Float](f func(x, out []T) bool, x []T, ws *sysWork[T], steps []T, evals *uint32) error {
	n := len(x)
	rootEps := sqrt(epsilon[T]())
	for j := range n {
		xj := x[j]
		var h T
		if steps != nil {
			h = steps[j]
		} else {
			h = T(rootEps * max(abs(xj), ws.sc[j]))
		}
		done := false
		for _, hh := range [2]T{h, -h} {
			xs := xj + hh
			hh = xs - xj
			x[j] = xs
			kind, ex, ev := sysCall(f, x, ws.fnw, evals)
			x[j] = xj
			switch kind {
			case evalGood:
				for i := range n {
					ws.jac[i*n+j] = T((ws.fnw[i]-ws.fv[i])/hh) * ws.sc[j]
				}
				done = true
			case evalNonFinite:
				return &NonFiniteValueError[T]{X: ex, Value: ev}
			case evalRefused:
				// Try the step in the other direction.
			}
			if done {
				break
			}
		}
		if !done {
			return &InvalidInputError{Reason: "a difference step leaves the allowed region"}
		}
	}
	return nil
}

func scaledNorm[T Float](x, sc []T) T {
	var s T
	for i := range x {
		q := x[i] / sc[i]
		s += T(q * q)
	}
	return sqrt(s)
}

// refreshJacobian computes J at x. It returns false when the call limit stops the run.
func refreshJacobian[T Float](f, jac func(x, out []T) bool, x []T, ws *sysWork[T], o SystemOptions[T], c *sysCounts) (bool, error) {
	n := len(x)
	if jac != nil {
		c.jevals++
		if !jac(x, ws.jac) {
			return false, &InvalidInputError{Reason: "the Jacobian refuses the point"}
		}
		for _, v := range ws.jac {
			if !isFinite(v) {
				return false, &InvalidInputError{Reason: "the Jacobian has a non-finite entry"}
			}
		}
		for k := range ws.jac {
			ws.jac[k] = T(ws.jac[k] * ws.sc[k%n])
		}
		return true, nil
	}
	if uint64(c.evals)+uint64(n) > uint64(o.MaxEvals) {
		return false, nil
	}
	if err := fdJacobian(f, x, ws, o.Step, &c.evals); err != nil {
		return false, err
	}
	return true, nil
}

func direction[T Float](ws *sysWork[T], n int, perm []int) (singular bool, cond, gg, tt T) {
	singular, cond = factor(ws, n, perm)
	if !singular {
		newtonStep(ws, n, perm)
	}
	for j := range n {
		var s T
		for i := range n {
			s += T(ws.jac[i*n+j] * ws.fv[i])
		}
		ws.g[j] = s
	}
	for i := range n {
		var s T
		for j := range n {
			s += T(ws.jac[i*n+j] * ws.g[j])
		}
		ws.jp[i] = s
	}
	return singular, cond, sysDot(ws.g, ws.g), sysDot(ws.jp, ws.jp)
}

// trial calls f at x + scale * p, leaves J p in ws.t and returns the ratio of the actual to the
// predicted reduction of |F|^2 (negative when the step is refused).
func trial[T Float](f func(x, out []T) bool, x []T, ws *sysWork[T], fnorm2 T, c *sysCounts) T {
	n := len(x)
	for j := range n {
		ws.xn[j] = x[j] + T(ws.sc[j]*ws.p[j])
	}
	c.iters++
	kind, _, _ := sysCall(f, ws.xn, ws.fnw, &c.evals)
	for i := range n {
		var s T
		for j := range n {
			s += T(ws.jac[i*n+j] * ws.p[j])
		}
		ws.t[i] = s
	}
	if kind != evalGood {
		return -1
	}
	var predNorm2 T
	for i := range ws.fv {
		q := ws.fv[i] + ws.t[i]
		predNorm2 += T(q * q)
	}
	pred := fnorm2 - predNorm2
	actual := fnorm2 - sysDot(ws.fnw, ws.fnw)
	switch {
	case pred > 0:
		return actual / pred
	case actual > 0:
		return 1
	}
	return -1
}

// accept does the Broyden update with the old J (and J p in ws.t), then takes the new point.
func accept[T Float](x []T, ws *sysWork[T]) {
	n := len(x)
	pp := sysDot(ws.p, ws.p)
	if pp > 0 {
		for i := range n {
			r := (ws.fnw[i] - ws.fv[i] - ws.t[i]) / pp
			for j := range n {
				ws.jac[i*n+j] += T(r * ws.p[j])
			}
		}
	}
	copy(x, ws.xn)
	copy(ws.fv, ws.fnw)
}

func updateRadius[T Float](d, ratio, pnorm T) T {
	switch {
	case ratio < 0.25:
		return T(pnorm * 0.25)
	case ratio > 0.75 && pnorm >= T(0.8*d):
		return 2 * d
	}
	return d
}

func sysStart[T Float](f func(x, out []T) bool, x []T, o SystemOptions[T], ws *sysWork[T], c *sysCounts) error {
	for j := range x {
		switch {
		case o.Scale != nil:
			ws.sc[j] = o.Scale[j]
		case x[j] == 0:
			ws.sc[j] = 1
		default:
			ws.sc[j] = abs(x[j])
		}
	}
	kind, ex, ev := sysCall(f, x, ws.fv, &c.evals)
	switch kind {
	case evalRefused:
		return &InvalidInputError{Reason: "the start point is not allowed"}
	case evalNonFinite:
		return &NonFiniteValueError[T]{X: ex, Value: ev}
	case evalGood:
		// The start point is allowed and finite.
	}
	return nil
}

// SolveSystem solves F(x) = 0 for n = len(x) unknowns (1 to 50) with a forward difference
// Jacobian. x is the start point and receives the result. f(x, out) fills the n residuals and
// returns false for a point that is not allowed. The errors are *InvalidInputError (n outside 1
// to 50, a bad option, a refused start point or difference step) and *NonFiniteValueError.
func SolveSystem[T Float](f func(x, out []T) bool, x []T, o SystemOptions[T]) (SystemRoot[T], error) {
	return solveSystem(f, nil, x, o)
}

// SolveSystemWithJacobian is SolveSystem with the Jacobian of the caller: jac(x, out) fills the
// row-major n*n slice out[i*n+j] = dF_i/dx_j and returns false when x is not allowed.
func SolveSystemWithJacobian[T Float](f, jac func(x, out []T) bool, x []T, o SystemOptions[T]) (SystemRoot[T], error) {
	if jac == nil {
		return SystemRoot[T]{}, &InvalidInputError{Reason: "the Jacobian function is nil"}
	}
	return solveSystem(f, jac, x, o)
}

func solveSystem[T Float](f, jac func(x, out []T) bool, x []T, o SystemOptions[T]) (SystemRoot[T], error) {
	if err := sysValidate(x, o); err != nil {
		return SystemRoot[T]{}, err
	}
	n := len(x)
	ws := carve[T](n)
	var c sysCounts
	if err := sysStart(f, x, o, ws, &c); err != nil {
		return SystemRoot[T]{}, err
	}
	fnorm2 := sysDot(ws.fv, ws.fv)
	d := 100 * max(scaledNorm(x, ws.sc), 1)
	smallF := sqrt(max(o.FTol, epsilon[T]()))
	perm := make([]int, n)
	needJac, rejects, updates := true, 0, 0
	cond := T(math.Inf(1))
	var stop SystemStop
outer:
	for {
		if sysMaxAbs(ws.fv) <= o.FTol {
			stop = SystemResidual
			break
		}
		if needJac {
			ok, err := refreshJacobian(f, jac, x, ws, o, &c)
			if err != nil {
				return SystemRoot[T]{}, err
			}
			if !ok {
				stop = SystemEvaluationLimit
				break
			}
			updates, rejects = 0, 0
		}
		singular, cn, gg, tt := direction(ws, n, perm)
		cond = cn
		if math.IsNaN(float64(gg)) || gg <= 0 {
			stop = SystemNoProgress
			break
		}
		for {
			dogleg(ws, !singular, d, gg, tt)
			pnorm := sqrt(sysDot(ws.p, ws.p))
			if c.evals >= o.MaxEvals {
				stop = SystemEvaluationLimit
				break outer
			}
			ratio := trial(f, x, ws, fnorm2, &c)
			d = updateRadius(d, ratio, pnorm)
			tiny := T(o.XTol * max(scaledNorm(x, ws.sc), 1))
			if ratio > 1e-4 {
				accept(x, ws)
				fnorm2 = sysDot(ws.fv, ws.fv)
				updates++
				rejects = 0
				fmax := sysMaxAbs(ws.fv)
				if fmax <= o.FTol {
					stop = SystemResidual
					break outer
				}
				if pnorm <= T(o.XTol*max(scaledNorm(x, ws.sc), 1)) {
					stop = noProgressOrStep(ws.fv, smallF)
					break outer
				}
				needJac = updates >= n
				break
			}
			rejects++
			if d <= tiny {
				stop = noProgressOrStep(ws.fv, smallF)
				break outer
			}
			if rejects >= 2 && updates > 0 {
				needJac = true
				break
			}
		}
	}
	return sysResult(stop, cond, x, ws, c), nil
}

// noProgressOrStep names the stop of a run whose step is too small or whose radius is spent.
func noProgressOrStep[T Float](fv []T, smallF T) SystemStop {
	if sysMaxAbs(fv) <= smallF {
		return SystemStep
	}
	return SystemNoProgress
}

func sysResult[T Float](stop SystemStop, cond T, x []T, ws *sysWork[T], c sysCounts) SystemRoot[T] {
	return SystemRoot[T]{
		Stop: stop, Residual: sysMaxAbs(ws.fv), Iterations: c.iters, Evaluations: c.evals,
		JacobianEvaluations: c.jevals, Condition: cond,
		X: append([]T(nil), x...), F: append([]T(nil), ws.fv...),
	}
}
