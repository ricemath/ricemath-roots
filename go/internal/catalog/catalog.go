// Package catalog contains the shared test functions. Go’s math may differ from
// libm in the last bit; route tolerances (each row’s halfwidth is at least 64 ulp
// of the function scale) cover that, and route P uses the Go function itself.
package catalog

import "math"

type v = float64

var exp, pow = math.Exp, math.Pow

// Problem identifies a test function and its parameters.
type Problem struct {
	Family string
	Params []float64
}

// Known reports whether the family belongs to the 29-family catalog.
func Known(family string) bool { return functions[family] != nil }

// F evaluates the function in float64.
func (p Problem) F(x float64) float64 { return functions[p.Family](x, p.Params) }

// D1 evaluates the first derivative, when available.
func (p Problem) D1(x float64) (float64, bool) { a, _, ok := p.derivatives(x); return a, ok }

// D2 evaluates the second derivative, when available.
func (p Problem) D2(x float64) (float64, bool) { _, b, ok := p.derivatives(x); return b, ok }

var functions = map[string]func(float64, []float64) float64{
	"f1":    func(x v, _ []v) v { return x * (x - 1) },
	"f2":    func(x v, _ []v) v { return v(x*x) - 1 },
	"f3":    func(x v, _ []v) v { return x * (x - 1) * (x - 2) * (x - 3) },
	"f4":    func(x v, _ []v) v { return choose(x == 1, 0, v(0.1*x)+math.Copysign(1, x-1)) },
	"f5":    func(x v, _ []v) v { return choose(x == 1, 0, 1/(1-x)) },
	"aps01": func(x v, _ []v) v { return math.Sin(x) - x/2 },
	"aps02": func(x v, _ []v) v { return -2 * aps02Sum(x, 3) },
	"aps03": func(x v, p []v) v { return p[0] * x * exp(p[1]*x) },
	"aps04": func(x v, p []v) v { return pow(x, p[0]) - p[1] },
	"aps05": func(x v, _ []v) v { return math.Sin(x) - 0.5 },
	"aps06": func(x v, p []v) v { return v(v(2*x*exp(-p[0]))-v(2*exp(-p[0]*x))) + 1 },
	"aps07": func(x v, p []v) v { return v((1+v((1-p[0])*(1-p[0])))*x) - v((1-v(p[0]*x))*(1-v(p[0]*x))) },
	"aps08": func(x v, p []v) v { return v(x*x) - pow(1-x, p[0]) },
	"aps09": func(x v, p []v) v { return v((1+pow(1-p[0], 4))*x) - pow(1-v(p[0]*x), 4) },
	"aps10": func(x v, p []v) v { return v(exp(-p[0]*x)*(x-1)) + pow(x, p[0]) },
	"aps11": func(x v, p []v) v { return (v(p[0]*x) - 1) / ((p[0] - 1) * x) },
	"aps12": func(x v, p []v) v { return pow(x, 1/p[0]) - pow(p[0], 1/p[0]) },
	"aps13": func(x v, _ []v) v { y := aps13Y(x); return choose(math.IsInf(y, 1), 0, x/exp(y)) },
	"aps14": func(x v, p []v) v { k := p[0] / 20; return choose(x <= 0, -k, k*(x/1.5+math.Sin(x)-1)) },
	"aps15": func(x v, p []v) v {
		return choose(x < 0, -0.859, choose(x > aps15Cut(p[0]), math.E-1.859, exp((p[0]+1)*x/2*1000)-1.859))
	},
	"fun1": func(x v, _ []v) v { return v(v(x*x*x)-v(2*x)) - 5 },
	"fun2": func(x v, _ []v) v { return 1 - 1/(x*x) },
	"fun3": func(x v, _ []v) v {
		d := x - 3
		return d * d * d
	},
	"fun4": func(x v, _ []v) v { return 6 * pow(x-2, 5) },
	"fun5": func(x v, _ []v) v { return pow(x, 9) },
	"fun6": func(x v, _ []v) v { return pow(x, 19) },
	"fun7": func(x v, _ []v) v { return choose(math.Abs(x) < 3.8e-4, 0, x*exp(-1/(x*x))) },
	"fun8": func(x v, _ []v) v {
		e := exp(-x)
		return -3062*(1-0.61489)*e/(0.61489+v((1-0.61489)*e)) - 1013 + 1628/x
	},
	"fun9": func(x v, _ []v) v { return exp(x) - 2 - 0.01/(x*x) + 0.000002/(x*x*x) },
}

func (p Problem) derivatives(x float64) (first, second v, ok bool) {
	n := parameter(p.Params)
	switch p.Family {
	case "f1":
		return v(2*x) - 1, 2, true
	case "f2":
		return 2 * x, 2, true
	case "f3":
		return v((v((v(4*x)-18)*x)+22)*x) - 6, v((v(12*x)-36)*x) + 22, true
	case "aps01":
		return math.Cos(x) - 0.5, -math.Sin(x), true
	case "aps05":
		return math.Cos(x), -math.Sin(x), true
	case "aps02":
		return 6 * aps02Sum(x, 4), -24 * aps02Sum(x, 5), true
	case "aps03":
		m := p.Params[1]
		return n * (1 + v(m*x)) * exp(m*x), n * m * (2 + v(m*x)) * exp(m*x), true
	case "aps04":
		return n * pow(x, n-1), n * (n - 1) * pow(x, n-2), true
	case "aps06":
		return v(2*exp(-n)) + v(2*n*exp(-n*x)), -2 * n * n * exp(-n*x), true
	case "aps07":
		return 1 + v((1-n)*(1-n)) + v(2*n*(1-v(n*x))), -2 * n * n, true
	case "aps08":
		return v(2*x) + v(n*pow(1-x, n-1)), 2 - v(n*(n-1)*pow(1-x, n-2)), true
	case "aps09":
		return 1 + pow(1-n, 4) + v(4*n*pow(1-v(n*x), 3)), -12 * n * n * (1 - v(n*x)) * (1 - v(n*x)), true
	case "aps10":
		return v(exp(-n*x)*(1-v(n*(x-1)))) + v(n*pow(x, n-1)), v(exp(-n*x)*(v(n*n*(x-1))-v(2*n))) + v(n*(n-1)*pow(x, n-2)), true
	default:
		return p.tailDerivatives(x, n)
	}
}

func (p Problem) tailDerivatives(x, n v) (first, second v, ok bool) {
	switch p.Family {
	case "aps11":
		return 1 / ((n - 1) * x * x), -2 / ((n - 1) * x * x * x), true
	case "aps12":
		c := 1 / n
		return c * pow(x, c-1), c * (c - 1) * pow(x, c-2), true
	case "aps13":
		y := aps13Y(x)
		return choose(math.IsInf(y, 1), 0, (1+v(2*y))/exp(y)), choose(math.IsInf(y, 1), 0, 2*(2-v(x*x))/pow(x, 5)/exp(y)), true
	case "aps14":
		return choose(x <= 0, 0, n/20*(1/1.5+math.Cos(x))), choose(x <= 0, 0, -n/20*math.Sin(x)), true
	case "aps15":
		inside := x >= 0 && x <= aps15Cut(n)
		k := (n + 1) / 2 * 1000
		return choose(inside, k*exp(k*x), 0), choose(inside, k*k*exp(k*x), 0), true
	default:
		return 0, 0, false
	}
}

func aps02Sum(x float64, k int) float64 {
	s := 0.0
	for i := 1; i <= 20; i++ {
		c, d := v((2*i-5)*(2*i-5)), x-v(i*i)
		dk := d
		for j := 1; j < k; j++ {
			dk *= d
		}
		s += c / dk
	}
	return s
}

func choose(ok bool, a, b v) v {
	if ok {
		return a
	}
	return b
}

func aps13Y(x float64) float64 {
	y := 1 / (x * x)
	if x == 0 || y > math.Log(math.MaxFloat64) {
		return math.Inf(1)
	}
	return y
}
func aps15Cut(n float64) float64 { return 2 * 1e-3 / (1 + n) }

func parameter(p []float64) float64 {
	for _, n := range p {
		return n
	}
	return 0
}
