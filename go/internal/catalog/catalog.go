// Package catalog contains the shared test functions. Go’s math may differ from
// libm in the last bit; route tolerances (each row’s halfwidth is at least 64 ulp
// of the function scale) cover that, and route P uses the Go function itself.
package catalog

import "math"

// Problem identifies a test function and its parameters.
type Problem struct {
	Family string
	Params []float64
}

// Known reports whether the family belongs to the 29-family catalog.
func Known(family string) bool {
	switch family {
	case "f1", "f2", "f3", "f4", "f5", "aps01", "aps02", "aps03", "aps04", "aps05", "aps06", "aps07", "aps08", "aps09", "aps10", "aps11", "aps12", "aps13", "aps14", "aps15", "fun1", "fun2", "fun3", "fun4", "fun5", "fun6", "fun7", "fun8", "fun9":
		return true
	}
	return false
}

// F evaluates the function in float64.
func (p Problem) F(x float64) float64 {
	switch p.Family {
	case "f1":
		return x * (x - 1)
	case "f2":
		return float64(x*x) - 1
	case "f3":
		return x * (x - 1) * (x - 2) * (x - 3)
	case "f4":
		if x > 1 {
			return 1 + float64(0.1*x)
		}
		if x < 1 {
			return -1 + float64(0.1*x)
		}
		return 0
	case "f5":
		if x != 1 {
			return 1 / (1 - x)
		}
		return 0
	case "aps01":
		return math.Sin(x) - x/2
	case "aps02":
		return -2 * aps02Sum(x, 3)
	case "aps03":
		return p.Params[0] * x * math.Exp(p.Params[1]*x)
	case "aps04":
		return math.Pow(x, p.Params[0]) - p.Params[1]
	case "aps05":
		return math.Sin(x) - 0.5
	case "aps06":
		return float64(float64(2*x*math.Exp(-p.Params[0]))-float64(2*math.Exp(-p.Params[0]*x))) + 1
	case "aps07":
		n := p.Params[0]
		return float64((1+float64((1-n)*(1-n)))*x) - float64((1-float64(n*x))*(1-float64(n*x)))
	case "aps08":
		return float64(x*x) - math.Pow(1-x, p.Params[0])
	case "aps09":
		n := p.Params[0]
		return float64((1+math.Pow(1-n, 4))*x) - math.Pow(1-float64(n*x), 4)
	case "aps10":
		return float64(math.Exp(-p.Params[0]*x)*(x-1)) + math.Pow(x, p.Params[0])
	case "aps11":
		return (float64(p.Params[0]*x) - 1) / ((p.Params[0] - 1) * x)
	case "aps12":
		return math.Pow(x, 1/p.Params[0]) - math.Pow(p.Params[0], 1/p.Params[0])
	case "aps13":
		return x / math.Exp(aps13Y(x))
	case "aps14":
		k := p.Params[0] / 20
		if x <= 0 {
			return -k
		}
		return k * (x/1.5 + math.Sin(x) - 1)
	case "aps15":
		if x < 0 {
			return -0.859
		}
		if x > aps15Cut(p.Params[0]) {
			return math.E - 1.859
		}
		return math.Exp((p.Params[0]+1)*x/2*1000) - 1.859
	default:
		return p.fun(x)
	}
}

func (p Problem) fun(x float64) float64 {
	switch p.Family {
	case "fun1":
		return float64(float64(x*x*x)-float64(2*x)) - 5
	case "fun2":
		return 1 - 1/(x*x)
	case "fun3":
		d := x - 3
		return d * d * d
	case "fun4":
		return 6 * math.Pow(x-2, 5)
	case "fun5":
		return math.Pow(x, 9)
	case "fun6":
		return math.Pow(x, 19)
	case "fun7":
		if math.Abs(x) < 3.8e-4 {
			return 0
		}
		return x * math.Exp(-1/(x*x))
	case "fun8":
		e := math.Exp(-x)
		return -3062*(1-0.61489)*e/(0.61489+float64((1-0.61489)*e)) - 1013 + 1628/x
	case "fun9":
		return math.Exp(x) - 2 - 0.01/(x*x) + 0.000002/(x*x*x)
	default:
		panic("unknown catalog family: " + p.Family)
	}
}

// D1 evaluates the first derivative, when available.
func (p Problem) D1(x float64) (float64, bool) {
	n := 0.0
	if len(p.Params) > 0 {
		n = p.Params[0]
	}
	switch p.Family {
	case "f1":
		return float64(2*x) - 1, true
	case "f2":
		return 2 * x, true
	case "f3":
		return float64((float64((float64(4*x)-18)*x)+22)*x) - 6, true
	case "aps01":
		return math.Cos(x) - 0.5, true
	case "aps02":
		return 6 * aps02Sum(x, 4), true
	case "aps03":
		return n * (1 + float64(p.Params[1]*x)) * math.Exp(p.Params[1]*x), true
	case "aps04":
		return n * math.Pow(x, n-1), true
	case "aps05":
		return math.Cos(x), true
	case "aps06":
		return float64(2*math.Exp(-n)) + float64(2*n*math.Exp(-n*x)), true
	case "aps07":
		return 1 + float64((1-n)*(1-n)) + float64(2*n*(1-float64(n*x))), true
	case "aps08":
		return float64(2*x) + float64(n*math.Pow(1-x, n-1)), true
	case "aps09":
		return 1 + math.Pow(1-n, 4) + float64(4*n*math.Pow(1-float64(n*x), 3)), true
	case "aps10":
		return float64(math.Exp(-n*x)*(1-float64(n*(x-1)))) + float64(n*math.Pow(x, n-1)), true
	case "aps11":
		return 1 / ((n - 1) * x * x), true
	case "aps12":
		c := 1 / n
		return c * math.Pow(x, c-1), true
	case "aps13":
		y := aps13Y(x)
		if math.IsInf(y, 1) {
			return 0, true
		}
		return (1 + float64(2*y)) / math.Exp(y), true
	case "aps14":
		if x <= 0 {
			return 0, true
		}
		return n / 20 * (1/1.5 + math.Cos(x)), true
	case "aps15":
		if x < 0 || x > aps15Cut(n) {
			return 0, true
		}
		k := (n + 1) / 2 * 1000
		return k * math.Exp(k*x), true
	default:
		return 0, false
	}
}

// D2 evaluates the second derivative, when available.
func (p Problem) D2(x float64) (float64, bool) {
	n := 0.0
	if len(p.Params) > 0 {
		n = p.Params[0]
	}
	switch p.Family {
	case "f1", "f2":
		return 2, true
	case "f3":
		return float64((float64(12*x)-36)*x) + 22, true
	case "aps01", "aps05":
		return -math.Sin(x), true
	case "aps02":
		return -24 * aps02Sum(x, 5), true
	case "aps03":
		return n * p.Params[1] * (2 + float64(p.Params[1]*x)) * math.Exp(p.Params[1]*x), true
	case "aps04":
		return n * (n - 1) * math.Pow(x, n-2), true
	case "aps06":
		return -2 * n * n * math.Exp(-n*x), true
	case "aps07":
		return -2 * n * n, true
	case "aps08":
		return 2 - float64(n*(n-1)*math.Pow(1-x, n-2)), true
	case "aps09":
		return -12 * n * n * (1 - float64(n*x)) * (1 - float64(n*x)), true
	case "aps10":
		return float64(math.Exp(-n*x)*(float64(n*n*(x-1))-float64(2*n))) + float64(n*(n-1)*math.Pow(x, n-2)), true
	case "aps11":
		return -2 / ((n - 1) * x * x * x), true
	case "aps12":
		c := 1 / n
		return c * (c - 1) * math.Pow(x, c-2), true
	case "aps13":
		y := aps13Y(x)
		if math.IsInf(y, 1) {
			return 0, true
		}
		return 2 * (2 - float64(x*x)) / math.Pow(x, 5) / math.Exp(y), true
	case "aps14":
		if x <= 0 {
			return 0, true
		}
		return -n / 20 * math.Sin(x), true
	case "aps15":
		if x < 0 || x > aps15Cut(n) {
			return 0, true
		}
		k := (n + 1) / 2 * 1000
		return k * k * math.Exp(k*x), true
	default:
		return 0, false
	}
}

func aps02Sum(x float64, k int) float64 {
	s := 0.0
	for i := 1; i <= 20; i++ {
		c, d := float64((2*i-5)*(2*i-5)), x-float64(i*i)
		dk := d
		for j := 1; j < k; j++ {
			dk *= d
		}
		s += c / dk
	}
	return s
}

func aps13Y(x float64) float64 {
	if x == 0 {
		return math.Inf(1)
	}
	y := 1 / (x * x)
	if y > math.Log(math.MaxFloat64) {
		return math.Inf(1)
	}
	return y
}
func aps15Cut(n float64) float64 { return 2 * 1e-3 / (1 + n) }
