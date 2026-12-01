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
func Known(family string) bool { return functions[family] != nil }

// F evaluates the function in float64.
func (p Problem) F(x float64) float64 { return functions[p.Family](x, p.Params) }

// D1 evaluates the first derivative, when available.
func (p Problem) D1(x float64) (float64, bool) { return p.derivative(x, first) }

// D2 evaluates the second derivative, when available.
func (p Problem) D2(x float64) (float64, bool) { return p.derivative(x, second) }

func (p Problem) derivative(x float64, table map[string]func(float64, []float64) float64) (float64, bool) {
	f := table[p.Family]
	if f == nil {
		return 0, false
	}
	return f(x, p.Params), true
}

var functions = map[string]func(float64, []float64) float64{
	"f1": func(x float64, p []float64) float64 { return x * (x - 1) },
	"f2": func(x float64, p []float64) float64 { return float64(x*x) - 1 },
	"f3": func(x float64, p []float64) float64 { return x * (x - 1) * (x - 2) * (x - 3) },
	"f4": func(x float64, p []float64) float64 {
		if x > 1 {
			return 1 + float64(0.1*x)
		}
		if x < 1 {
			return -1 + float64(0.1*x)
		}
		return 0
	},
	"f5": func(x float64, p []float64) float64 {
		if x != 1 {
			return 1 / (1 - x)
		}
		return 0
	},
	"aps01": func(x float64, p []float64) float64 { return math.Sin(x) - x/2 },
	"aps02": func(x float64, p []float64) float64 { return -2 * aps02Sum(x, 3) },
	"aps03": func(x float64, p []float64) float64 { return p[0] * x * math.Exp(p[1]*x) },
	"aps04": func(x float64, p []float64) float64 { return math.Pow(x, p[0]) - p[1] },
	"aps05": func(x float64, p []float64) float64 { return math.Sin(x) - 0.5 },
	"aps06": func(x float64, p []float64) float64 {
		return float64(float64(2*x*math.Exp(-p[0]))-float64(2*math.Exp(-p[0]*x))) + 1
	},
	"aps07": func(x float64, p []float64) float64 {
		return float64((1+float64((1-p[0])*(1-p[0])))*x) - float64((1-float64(p[0]*x))*(1-float64(p[0]*x)))
	},
	"aps08": func(x float64, p []float64) float64 { return float64(x*x) - math.Pow(1-x, p[0]) },
	"aps09": func(x float64, p []float64) float64 {
		return float64((1+math.Pow(1-p[0], 4))*x) - math.Pow(1-float64(p[0]*x), 4)
	},
	"aps10": func(x float64, p []float64) float64 { return float64(math.Exp(-p[0]*x)*(x-1)) + math.Pow(x, p[0]) },
	"aps11": func(x float64, p []float64) float64 { return (float64(p[0]*x) - 1) / ((p[0] - 1) * x) },
	"aps12": func(x float64, p []float64) float64 { return math.Pow(x, 1/p[0]) - math.Pow(p[0], 1/p[0]) },
	"aps13": func(x float64, p []float64) float64 { return x / math.Exp(aps13Y(x)) },
	"aps14": func(x float64, p []float64) float64 {
		k := p[0] / 20
		if x <= 0 {
			return -k
		}
		return k * (x/1.5 + math.Sin(x) - 1)
	},
	"aps15": func(x float64, p []float64) float64 {
		if x < 0 {
			return -0.859
		}
		if x > aps15Cut(p[0]) {
			return math.E - 1.859
		}
		return math.Exp((p[0]+1)*x/2*1000) - 1.859
	},
	"fun1": func(x float64, p []float64) float64 { return float64(float64(x*x*x)-float64(2*x)) - 5 },
	"fun2": func(x float64, p []float64) float64 { return 1 - 1/(x*x) },
	"fun3": func(x float64, p []float64) float64 {
		d := x - 3
		return d * d * d
	},
	"fun4": func(x float64, p []float64) float64 { return 6 * math.Pow(x-2, 5) },
	"fun5": func(x float64, p []float64) float64 { return math.Pow(x, 9) },
	"fun6": func(x float64, p []float64) float64 { return math.Pow(x, 19) },
	"fun7": func(x float64, p []float64) float64 {
		if math.Abs(x) < 3.8e-4 {
			return 0
		}
		return x * math.Exp(-1/(x*x))
	},
	"fun8": func(x float64, p []float64) float64 {
		e := math.Exp(-x)
		return -3062*(1-0.61489)*e/(0.61489+float64((1-0.61489)*e)) - 1013 + 1628/x
	},
	"fun9": func(x float64, p []float64) float64 { return math.Exp(x) - 2 - 0.01/(x*x) + 0.000002/(x*x*x) },
}

var first = map[string]func(float64, []float64) float64{
	"f1":    func(x float64, p []float64) float64 { return float64(2*x) - 1 },
	"f2":    func(x float64, p []float64) float64 { return 2 * x },
	"f3":    func(x float64, p []float64) float64 { return float64((float64((float64(4*x)-18)*x)+22)*x) - 6 },
	"aps01": func(x float64, p []float64) float64 { return math.Cos(x) - 0.5 },
	"aps02": func(x float64, p []float64) float64 { return 6 * aps02Sum(x, 4) },
	"aps03": func(x float64, p []float64) float64 {
		p[0] := p[0]
		return p[0] * (1 + float64(p[1]*x)) * math.Exp(p[1]*x)
	},
	"aps04": func(x float64, p []float64) float64 { p[0] := p[0]; return p[0] * math.Pow(x, p[0]-1) },
	"aps05": func(x float64, p []float64) float64 { return math.Cos(x) },
	"aps06": func(x float64, p []float64) float64 {
		return float64(2*math.Exp(-p[0])) + float64(2*p[0]*math.Exp(-p[0]*x))
	},
	"aps07": func(x float64, p []float64) float64 {
		return 1 + float64((1-p[0])*(1-p[0])) + float64(2*p[0]*(1-float64(p[0]*x)))
	},
	"aps08": func(x float64, p []float64) float64 {
		p[0] := p[0]
		return float64(2*x) + float64(p[0]*math.Pow(1-x, p[0]-1))
	},
	"aps09": func(x float64, p []float64) float64 {
		return 1 + math.Pow(1-p[0], 4) + float64(4*p[0]*math.Pow(1-float64(p[0]*x), 3))
	},
	"aps10": func(x float64, p []float64) float64 {
		return float64(math.Exp(-p[0]*x)*(1-float64(p[0]*(x-1)))) + float64(p[0]*math.Pow(x, p[0]-1))
	},
	"aps11": func(x float64, p []float64) float64 { p[0] := p[0]; return 1 / ((p[0] - 1) * x * x) },
	"aps12": func(x float64, p []float64) float64 {
		c := 1 / p[0]
		return c * math.Pow(x, c-1)
	},
	"aps13": func(x float64, p []float64) float64 {
		y := aps13Y(x)
		if math.IsInf(y, 1) {
			return 0
		}
		return (1 + float64(2*y)) / math.Exp(y)
	},
	"aps14": func(x float64, p []float64) float64 {
		if x <= 0 {
			return 0
		}
		return p[0] / 20 * (1/1.5 + math.Cos(x))
	},
	"aps15": func(x float64, p []float64) float64 {
		if x < 0 || x > aps15Cut(p[0]) {
			return 0
		}
		k := (p[0] + 1) / 2 * 1000
		return k * math.Exp(k*x)
	},
}

var second = map[string]func(float64, []float64) float64{
	"f1":    func(x float64, p []float64) float64 { return 2 },
	"f2":    func(x float64, p []float64) float64 { return 2 },
	"f3":    func(x float64, p []float64) float64 { return float64((float64(12*x)-36)*x) + 22 },
	"aps01": func(x float64, p []float64) float64 { return -math.Sin(x) },
	"aps05": func(x float64, p []float64) float64 { return -math.Sin(x) },
	"aps02": func(x float64, p []float64) float64 { return -24 * aps02Sum(x, 5) },
	"aps03": func(x float64, p []float64) float64 { return p[0] * p[1] * (2 + float64(p[1]*x)) * math.Exp(p[1]*x) },
	"aps04": func(x float64, p []float64) float64 { p[0] := p[0]; return p[0] * (p[0] - 1) * math.Pow(x, p[0]-2) },
	"aps06": func(x float64, p []float64) float64 { p[0] := p[0]; return -2 * p[0] * p[0] * math.Exp(-p[0]*x) },
	"aps07": func(x float64, p []float64) float64 { p[0] := p[0]; return -2 * p[0] * p[0] },
	"aps08": func(x float64, p []float64) float64 {
		p[0] := p[0]
		return 2 - float64(p[0]*(p[0]-1)*math.Pow(1-x, p[0]-2))
	},
	"aps09": func(x float64, p []float64) float64 {
		return -12 * p[0] * p[0] * (1 - float64(p[0]*x)) * (1 - float64(p[0]*x))
	},
	"aps10": func(x float64, p []float64) float64 {
		return float64(math.Exp(-p[0]*x)*(float64(p[0]*p[0]*(x-1))-float64(2*p[0]))) + float64(p[0]*(p[0]-1)*math.Pow(x, p[0]-2))
	},
	"aps11": func(x float64, p []float64) float64 { p[0] := p[0]; return -2 / ((p[0] - 1) * x * x * x) },
	"aps12": func(x float64, p []float64) float64 {
		c := 1 / p[0]
		return c * (c - 1) * math.Pow(x, c-2)
	},
	"aps13": func(x float64, p []float64) float64 {
		y := aps13Y(x)
		if math.IsInf(y, 1) {
			return 0
		}
		return 2 * (2 - float64(x*x)) / math.Pow(x, 5) / math.Exp(y)
	},
	"aps14": func(x float64, p []float64) float64 {
		if x <= 0 {
			return 0
		}
		return -p[0] / 20 * math.Sin(x)
	},
	"aps15": func(x float64, p []float64) float64 {
		if x < 0 || x > aps15Cut(p[0]) {
			return 0
		}
		k := (p[0] + 1) / 2 * 1000
		return k * k * math.Exp(k*x)
	},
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
