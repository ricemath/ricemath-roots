# ricemath-roots

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

## In plain words

This library finds a [root](https://en.wikipedia.org/wiki/Zero_of_a_function) of a [function](https://en.wikipedia.org/wiki/Function_%28mathematics%29), which is an input for which the function gives zero. You give it your function and an <abbr title="The range of numbers between two ends, a and b.">interval</abbr>, and it gives back the root as a decimal number.

**What you can do with it:**
- Solve `f(x) = 0` when you know an interval with a <abbr title="A change of sign: the function is positive at one end and negative at the other end.">sign change</abbr>: use [brent](#brent) as the safe first choice, or [bisect](#bisect), [toms748](#toms748), [chandrupatla](#chandrupatla), [itp](#itp) or [ridders](#ridders).
- Solve with fewer steps when you can also write the [slope](https://en.wikipedia.org/wiki/Slope) (the [derivative](https://en.wikipedia.org/wiki/Derivative)) of your function: use [newton](#newton), or [halley](#halley) when you can also give the [second derivative](https://en.wikipedia.org/wiki/Second_derivative).
- Find an interval when you only know a place to start: use [expand_bracket](#expand_bracket), then give the result to a solver.
- Set how exact the answer must be, and check your settings: use [Options::default](#optionsdefault), [Options::tolerance](#optionstolerance), [Options::converged](#optionsconverged) and [Options::validate](#optionsvalidate).
- Solve many similar problems in one call: use [bisect_batch](#bisect_batch) or [chandrupatla_batch](#chandrupatla_batch), and ask [batch_kernel](#batch_kernel) which code path runs.
- Find out how a root moves when a <abbr title="A number in your equation that you can change, such as an interest rate or a mass.">parameter</abbr> moves: use [attach_derivative](#attach_derivative).

**Who uses it:**
- Finance analysts. They find the interest rate that makes the balance of a [loan](https://en.wikipedia.org/wiki/Loan) zero after a given number of months.
- Mechanical and civil engineers. They solve formulas that have the unknown on both sides, such as the [Colebrook equation](https://en.wikipedia.org/wiki/Colebrook_equation) for friction in a pipe.
- Astronomers. They solve [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) to find where a planet is on its orbit at a given time.
- Scientists and programmers who run a model for thousands of cases. They solve all cases with one batch call.
- Programmers who need to know how an answer changes when an input changes ([sensitivity analysis](https://en.wikipedia.org/wiki/Sensitivity_analysis)).

**Main topics:**
- [Root-finding algorithms](https://en.wikipedia.org/wiki/Root-finding_algorithm): step-by-step methods that search for a zero of a function.
- [Intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem): a continuous function that changes sign on an interval must be zero somewhere inside it. This is why a sign change is the key input.
- [Bisection method](https://en.wikipedia.org/wiki/Bisection_method): cut the interval in half again and again. It is slow and always works.
- [Interpolation](https://en.wikipedia.org/wiki/Interpolation) methods: use values that you already know to guess a better next point. The library offers [Brent's method](https://en.wikipedia.org/wiki/Brent%27s_method), [Ridders' method](https://en.wikipedia.org/wiki/Ridders%27_method), [Chandrupatla's method](https://en.wikipedia.org/wiki/Chandrupatla%27s_method) and the [ITP method](https://en.wikipedia.org/wiki/ITP_method).
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) and [Halley's method](https://en.wikipedia.org/wiki/Halley%27s_method): use the slope (and the curvature) to jump to a better point.
- [Implicit function theorem](https://en.wikipedia.org/wiki/Implicit_function_theorem) with [dual numbers](https://en.wikipedia.org/wiki/Dual_number): the rule that gives how a root changes with a parameter.
- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) and [machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon): why answers are exact only to a small <abbr title="The largest width that the final interval may have. A smaller tolerance gives a more exact answer and needs more work.">tolerance</abbr>.
- [SIMD](https://en.wikipedia.org/wiki/SIMD): one instruction works on many numbers at once. The batch functions can use it.

**A small example.** The equation `x^3 - 2x - 5 = 0` has a root between 2 and 3. This code finds it (the doc test of the crate checks the result to within `1e-11`):

```rust
use ricemath_roots::{Options, bisect};
let r = bisect(|x: f64| x * x * x - 2.0 * x - 5.0, 2.0, 3.0, &Options::default()).unwrap();
// r.root is 2.0945514815423265 to within 1e-11
```

The same call with `brent` on `x * x - 2.0` over `[0.0, 2.0]` gives a root close to the square root of 2 (1.41421356...). The drawing shows how bisection closes in on that root.

![The curve x squared minus 2 on the interval from 0 to 2, with the two ends, the first two midpoints 1 and 1.5, and the root near 1.41421](../images/roots-bracket-bisection.svg)

The library works in Rust. The pages of other languages show the same functions.

The [C library](../c-api.md#prebuilt-archives) has normal archives, which are recommended,
and fixed x86-64-v3 and x86-64-v4 archives for Linux and Windows. The fixed archives
need all processor features of their level. They give the same result bits.

The function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. The ratio result is exact when the formula has only `+`, `-`, `*`, `/` and whole powers. A 64-bit integer that `f64` cannot hold is an error: `9_007_199_254_740_993_i64.to_f64()` gives `None`, and `7_u32.to_f64()` gives `Some(7.0)`. `(1, 3).to_f64()` gives `Some(0.3333333333333333)`, rounded one time. The file `docs/number-forms.tsv` has the list of the forms of each function.

## Words to know

- **[Function](https://en.wikipedia.org/wiki/Function_%28mathematics%29):** a rule that takes one number and gives one number. You write it in your own code.
- **[Root](https://en.wikipedia.org/wiki/Zero_of_a_function):** an input for which the function gives zero.
- **[Interval](https://en.wikipedia.org/wiki/Interval_%28mathematics%29):** the range of numbers between two ends, `a` and `b`.
- **Bracket:** an interval where the function has a different sign at each end. The sign is plus or minus. A [continuous](https://en.wikipedia.org/wiki/Continuous_function) function must be zero somewhere inside a bracket (see the [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem)).
- **[Continuous](https://en.wikipedia.org/wiki/Continuous_function):** a function with no jump. You can draw it without lifting the pen.
- **Sign change:** the function is positive at one end and negative at the other end.
- **[Pole](https://en.wikipedia.org/wiki/Pole_%28complex_analysis%29):** a point where the function goes to infinity. The sign changes there, but there is no root.
- **Tolerance:** how small the final interval must be. A smaller tolerance gives a more exact answer and needs more work. The library uses an absolute part (`xtol`) and a relative part (`rtol`): the allowed width is `xtol + rtol * |x|`. The relative part is like [relative error](https://en.wikipedia.org/wiki/Approximation_error).
- **[Iteration](https://en.wikipedia.org/wiki/Iteration):** one round of the search. Each round makes the interval smaller or the estimate better.
- **Evaluation:** one call of your function.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** the [slope](https://en.wikipedia.org/wiki/Slope) of the function. It tells how fast the output changes when the input changes.
- **[Second derivative](https://en.wikipedia.org/wiki/Second_derivative):** the slope of the slope.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** cut the interval in half again and again.
- **[Interpolation](https://en.wikipedia.org/wiki/Interpolation):** use values that you already know to guess a good next point.
- **[Secant step](https://en.wikipedia.org/wiki/Secant_method):** an interpolation step that draws a straight line through two known points and uses the place where the line crosses zero.
- **[Inverse quadratic interpolation](https://en.wikipedia.org/wiki/Inverse_quadratic_interpolation):** an interpolation step that fits a curve through three known points.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** "not a number". It is the result of an invalid calculation, such as 0 divided by 0.
- **[`f64`](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) and [`f32`](https://en.wikipedia.org/wiki/Single-precision_floating-point_format):** two sizes of decimal number. `f64` is more exact.
- **[Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon):** the gap between 1 and the next number that the number type can store. The default relative tolerance is 4 times this gap.
- **[Dimensionless](https://en.wikipedia.org/wiki/Dimensionless_quantity):** a number with no unit.
- **[Parameter](https://en.wikipedia.org/wiki/Parameter):** a number in your equation that you can change.
- **[Dual number](https://en.wikipedia.org/wiki/Dual_number):** a number that carries a value and the derivatives of that value. It is a way to [calculate derivatives by program](https://en.wikipedia.org/wiki/Automatic_differentiation).
- **Lane:** one interval in a batch call.
- **[SIMD](https://en.wikipedia.org/wiki/SIMD):** one instruction works on many numbers at once.
- **`no_std`:** the library can run on a small device that has no operating system (see [embedded system](https://en.wikipedia.org/wiki/Embedded_system)).
- **Unit U and unit V:** this page uses U for the unit of the input `x` and V for the unit of the output `f(x)`. The library does not check units.

## How the parts fit together

- **Settings:** every solver takes the same `Options`: `xtol`, `rtol` and `max_iter`. Start from [Options::default](#optionsdefault), change a field, then call [Options::validate](#optionsvalidate). The solvers use [Options::tolerance](#optionstolerance) and [Options::converged](#optionsconverged) to decide when to stop.
- **No interval yet:** call [expand_bracket](#expand_bracket). It returns `lo` and `hi`. Give them to a solver as `a` and `b`.
- **Interval, no derivative:** call [brent](#brent) first. Use [bisect](#bisect) for the simplest and most certain method, [toms748](#toms748) when each call of your function is costly, [chandrupatla](#chandrupatla), [itp](#itp) or [ridders](#ridders) for other mixes of speed and safety.
- **Interval and derivative:** call [newton](#newton) (slope) or [halley](#halley) (slope and second derivative). They need a start point `x0` inside the interval. When a derivative step is not safe, they halve the interval.
- **Many intervals:** call [bisect_batch](#bisect_batch) or [chandrupatla_batch](#chandrupatla_batch). Each lane gives the same bits as the single function. [batch_kernel](#batch_kernel) only reports the code path.
- **After the solve:** call [attach_derivative](#attach_derivative) to get how the root changes with a parameter.
- **Numbers with an uncertainty:** no function takes one. Read the [guide](https://github.com/ricemath/ricemath-roots/blob/main/docs/guide/numbers-with-an-uncertainty.md).

![A map of the calls: Options feeds every solver; expand_bracket finds an interval; the interval goes to a bracketing solver, to newton or halley, or to the batch functions; attach_derivative comes after a solve](../images/roots-call-map.svg)

## Find a root in an interval

These functions need an interval with a sign change. They never leave the interval. They need no derivative. Pick `brent` when you do not know which one to use.

### bisect

**In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Bisection: it halves the interval and keeps the half with the sign change.

**More detail:** The result is a number whose function value is close to zero, inside a final interval that meets the tolerance. Each step tests the midpoint and keeps the half where the sign changes, so the interval is half as wide after each step. This follows from the [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem). The method is [bisection](https://en.wikipedia.org/wiki/Bisection_method). It makes 2 calls of `f` for the ends and 1 call for each step. When `xtol` is above 0, it needs at most `ceil(log2(|b - a| / xtol))` steps.

![The curve x squared minus 2 on the interval from 0 to 2, with the two ends, the first two midpoints 1 and 1.5, and the root near 1.41421](../images/roots-bracket-bisection.svg)

**How it fits:** Use [brent](#brent) when you want fewer calls of `f`. Use [bisect_batch](#bisect_batch) for many intervals. Get an interval from [expand_bracket](#expand_bracket) if you have none.

**Sources:** derived, derived in the method page. Method: `docs/methods/bisect.md#bisect`.

### brent

**In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

**More detail:** The result has the same meaning as for [bisect](#bisect): a root inside a final interval that meets the tolerance. [Brent's method](https://en.wikipedia.org/wiki/Brent%27s_method) tries a [secant step](https://en.wikipedia.org/wiki/Secant_method) or a step of [inverse quadratic interpolation](https://en.wikipedia.org/wiki/Inverse_quadratic_interpolation). It accepts the step only when the step stays safely inside the bracket and improves on the recent step size. Otherwise it halves the bracket. Each iteration calls `f` once, after the 2 calls for the ends. It also stops at an exact zero, or when the two ends are neighbouring floats.

**How it fits:** Use [bisect](#bisect) when you want a fixed halving, or [toms748](#toms748) when each call of `f` is costly. Get a bracket from [expand_bracket](#expand_bracket) first if you have none. Use the batch functions for many intervals.

**Sources:** Brent (1973), Algorithms for Minimization Without Derivatives, chapter 4, section 2, pages 48-51 (read directly; algorithm). Method: `docs/methods/brent.md#brent`.

### toms748

**In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

**More detail:** TOMS 748 is Algorithm 748 of the ACM Transactions on Mathematical Software. Each cycle makes two [interpolation](https://en.wikipedia.org/wiki/Interpolation) steps (`k = 2`), then one [secant](https://en.wikipedia.org/wiki/Secant_method) step of double length. A bisection step follows when the cycle did not halve the bracket. The first iteration is a secant step. Later iterations use at most four calls of `f`. The tests check that the call count stays within 3 times the count that bisection would need. The counts in the result include only the work that the search did.

**How it fits:** Use [brent](#brent) when you want one call of `f` per iteration. Use [bisect](#bisect) when you want the simplest method.

**Sources:** Alefeld and others (1995), Algorithm 748: enclosing zeros of continuous functions (not read; taken from SciPy 1.16.3 (BSD-3-Clause), scipy.optimize; algorithm). Method: `docs/methods/toms748.md#toms748`. Gap: the paper (Alefeld, Potra and Shi 1995) was not read and has no locator; taken from scipy.

### chandrupatla

**In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

**More detail:** [Chandrupatla's method](https://en.wikipedia.org/wiki/Chandrupatla%27s_method) is a hybrid of [inverse quadratic interpolation](https://en.wikipedia.org/wiki/Inverse_quadratic_interpolation) and [bisection](https://en.wikipedia.org/wiki/Bisection_method). It tries the interpolation step when the scaled coordinates of the three latest points pass the method's test for a safe step. Otherwise it takes the midpoint. Each iteration calls `f` once. The estimate is the end of the bracket with the smaller absolute function value. The search stops by the full width of the bracket.

**How it fits:** Use [brent](#brent) for a different safeguard on interpolation, or [bisect](#bisect) for plain halving. Use [chandrupatla_batch](#chandrupatla_batch) for many intervals.

**Sources:** Chandrupatla (1997), A new hybrid quadratic/bisection algorithm for finding the zero of a nonlinear function without using derivatives (not read; taken from SciPy 1.16.3 (BSD-3-Clause), scipy.optimize; algorithm). Method: `docs/methods/chandrupatla.md#chandrupatla`. Gap: the paper was not read and has no locator; taken from scipy.

### itp

**In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

**More detail:** The name ITP means interpolate, truncate, project. The method starts from [regula falsi](https://en.wikipedia.org/wiki/False_position_method) (a straight-line guess), pulls the guess toward the middle (truncate), and then keeps it inside a window around the middle (project). This keeps the worst case of bisection: in the tests, the call count is at most the bisection bound plus 1. The library fixes the parameters of the method: `kappa1` = 0.2 / (b - a) of the start bracket, `kappa2` = 2 and `n0` = 1. Each iteration calls `f` once. The [ITP method](https://en.wikipedia.org/wiki/ITP_method) suits you when you need a firm limit on the work.

**How it fits:** Use [bisect](#bisect) for the plainest halving, or [brent](#brent) for interpolation with a different safeguard.

**Sources:** Oliveira and others (2020), The ITP method (title as given in spec/itp.yaml; volume, pages and doi not checked) (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); algorithm). Method: `docs/methods/itp.md#itp`. Gap: the paper was not read and has no locator; title, volume and doi not checked.

### ridders

**In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. You can give them in any order.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** `f(a)` and `f(b)` have the same sign and neither is 0; an end is not finite; an option is not valid; `f` returns NaN or infinity; or the search uses `max_iter` iterations before it meets the tolerance.

**Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

**More detail:** [Ridders' method](https://en.wikipedia.org/wiki/Ridders%27_method) tests the midpoint, then fits an exponential curve through the three known values and uses it to correct the guess. The library scales the function values to avoid overflow in the fit. A fit that fails uses only bisection. There are two calls of `f` for the ends and at most two for each iteration. Apart from rounding, each iteration at least halves the bracket.

**How it fits:** Use [bisect](#bisect) when you want one call of `f` per iteration, or [brent](#brent) for interpolation.

**Sources:** Ridders (1979), A new algorithm for computing a single root of a real continuous function (not read; taken from SciPy 1.16.3 (BSD-3-Clause), scipy.optimize; see-also). Method: `docs/methods/ridders.md#ridders`.

## Find a root with derivatives

These functions are fast when you know the slope of your function. When a derivative step is not safe, they use bisection instead. A zero or infinite derivative is not an error.

### newton

**In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns the pair `(f(x), f'(x))`; the slope `f'(x)` has unit V per U. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `max_iter` iterations first.

**Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

**More detail:** [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) replaces the function by its [tangent line](https://en.wikipedia.org/wiki/Tangent) at the current point. The next point is where that line crosses zero: `x1 = x0 - f(x0) / f'(x0)`. This library keeps a bracket. It refuses a step and halves the bracket instead when the step leaves the open bracket, when the derivative is 0 or not finite, or when the bracket did not shrink to half its width over the last two iterations. Each iteration calls `f` once, and the call returns the value and the slope.

![The curve x squared minus 2 with the tangent at x0 = 1, which crosses zero at 1.5](../images/roots-newton-step.svg)

**How it fits:** Use [halley](#halley) when you can also give the second derivative. Use [brent](#brent) when you cannot give the slope. You still need an interval, from [expand_bracket](#expand_bracket) if you have none.

**Sources:** SciPy developers (2025), SciPy 1.16.3 (BSD-3-Clause), scipy.optimize, scipy/optimize/_zeros_py.py, function newton (behaviour reference) (read directly; see-also). Method: `docs/methods/newton.md#newton`.

### halley

**In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns the triple `(f(x), f'(x), f''(x))`; the second derivative has unit V per U squared. It must return a finite function value.
- `a` and `b`: the two ends of the interval (unit U). Both are finite. `f` must change sign between them.
- `x0`: the first guess (unit U). It is finite and inside the closed interval.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.

**Result:** The root (unit U), the function value there (unit V), the final interval, the number of iterations, the number of calls of `f`, and the reason that the search stopped.

**It fails when:** an end or `x0` is not finite; `x0` is outside the interval; an option is not valid; the values at the ends have the same sign and neither is 0; `f` returns a NaN or infinite function value; or the search uses `max_iter` iterations first.

**Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

**More detail:** [Halley's method](https://en.wikipedia.org/wiki/Halley%27s_method) uses the value, the slope and the second derivative at the current point to make a better step than [newton](#newton). It has the same safeguards: the library keeps a bracket and halves it when a step is refused. Each iteration calls `f` once, and the call returns all three numbers. The second derivative has unit V per U squared.

**How it fits:** Use [newton](#newton) when only the slope is easy to write. Use [brent](#brent) when you have no derivatives.

**Sources:** SciPy developers (2025), SciPy 1.16.3 (BSD-3-Clause), scipy.optimize, scipy/optimize/_zeros_py.py, function newton, Halley step (behaviour reference) (read directly; see-also). Method: `docs/methods/newton.md#halley`.

## Find an interval

Use this function when you have no interval yet.

### expand_bracket

**In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

**Inputs:**
- `f`: your function. It takes `x` (unit U) and returns `f(x)` (unit V). It must return a finite number.
- `a` and `b`: the start interval (unit U). Both are finite. You can give them in any order.
- `factor`: how much the width grows at each step. It is dimensionless, finite and greater than 1. A value of 2 doubles the width.
- `max_steps`: the largest number of widening steps. It is a count. It can be 0, and then the function only checks the start interval.

**Result:** The ends `lo` and `hi` (unit U), the values `f_lo` and `f_hi` (unit V), and the number of calls of `f`. Give `lo` and `hi` to a solver.

**It fails when:** `factor` is not finite or is not greater than 1; an end is not finite (also after a widening that overflows); `f` returns NaN or infinity; or no zero and no sign change appear within `max_steps`.

**Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.

**More detail:** The function widens the interval about its fixed centre `c`: each step sets `lo = c - factor * (c - lo)` and `hi = c + factor * (hi - c)`. One step makes two calls of `f`, so the call count is at most `2 + 2 * max_steps`. It stops at the first zero or [sign change](https://en.wikipedia.org/wiki/Intermediate_value_theorem). A start interval that already has one needs no widening. A sign change across a [pole](https://en.wikipedia.org/wiki/Pole_%28complex_analysis%29) is not a root, so check the answer of the solver afterwards.

**How it fits:** Give `lo` and `hi` to [brent](#brent), [bisect](#bisect) or another solver. For [newton](#newton) and [halley](#halley), also choose a start point `x0` inside the interval.

**Sources:** SciPy developers (2025), SciPy 1.16.3 (BSD-3-Clause), scipy.optimize, scipy/optimize/_bracket.py, signature and parameter text (behaviour reference) (read directly; see-also). Method: `docs/methods/bracket.md#expand_bracket`.

## Find all roots of a polynomial

These functions are in the Rust module `ricemath_roots::polynomial`. They find real and complex roots of a polynomial with real coefficients. Give the coefficients of `polynomial_roots` with the constant term first (ascending powers): `c[0] + c[1] x + ... + c[n] x^n`. `quadratic_roots` and `cubic_roots` use the usual names: `a x^2 + b x + c` and `a x^3 + b x^2 + c x + d`. Nothing is allocated: you give the output and work slices. They work for `f32` and `f64`.

**Other languages:** The C library has `rm_roots_quadratic`, `rm_roots_cubic`, `rm_roots_polynomial`, `rm_roots_polynomial_errors` and `rm_roots_polynomial_work_len` (with `_f32` twins, except the work length). C, C#, Java, Python (ctypes), Perl, Fortran, MATLAB and Octave (`ricemath.roots.polynomial_roots` and the other four), R (`roots_polynomial` and the other four) and COBOL (`CALL "rm_roots_polynomial"`) have them. Go (`QuadraticRoots`, `CubicRoots`, `PolynomialRoots`, `PolynomialRootErrors`, `PolynomialRootsWorkLen`), Ada (`Quadratic_Roots` and the other four, in `Generic_Polynomial`), JavaScript and WebAssembly (`quadraticRoots` and the other four) and the Excel add-in (`ROOTS.QUADRATIC_ROOTS` and the other four) have them as native ports, with no call into the C library. There is no `excel-xll/` folder, so there is no Excel XLL binding. The Python pyo3 module keeps the names in `keep.rs` only. The plain call comes first on each language page.

### quadratic_roots

**In plain words:** Finds the two roots of `a x^2 + b x + c`, real or complex. Use it for degree 2.

**Inputs:**
- `a`, `b` and `c`: the coefficients. They are finite. `a` is not 0. The roots have the unit of `x`.

**Result:** Two real parts `re` and two imaginary parts `im` (unit of `x`). Real roots come in ascending order. A complex pair has the positive imaginary part first.

**It fails when:** a coefficient is not finite, `a` is 0, or `a` is so small against `b` and `c` that the root is beyond the float range.

**Method:** `q = -(b + sign(b) sqrt(D)) / 2` with `D = b^2 - 4ac`. The roots are `q / a` and `c / q`, so no digits are lost by cancellation. `D` uses an exact product split, and a power of 2 scales the coefficients so `D` cannot overflow.

**More detail:** The same method is in many textbooks on [numerical stability](https://en.wikipedia.org/wiki/Quadratic_equation#Numerical_calculation).

**How it fits:** Use [cubic_roots](#cubic_roots) for degree 3 and [polynomial_roots](#polynomial_roots) for any degree.

```rust
use ricemath_roots::polynomial::quadratic_roots;
let r = quadratic_roots(1.0_f64, -3.0, 2.0).unwrap();
assert_eq!((r.re, r.im), ([1.0, 2.0], [0.0, 0.0]));
```

**Sources:** derived, derived in the method page. Method: `docs/methods/polynomial.md#quadratic_roots`.

### cubic_roots

**In plain words:** Finds the three roots of `a x^3 + b x^2 + c x + d`, real or complex. Use it for degree 3.

**Inputs:**
- `a`, `b`, `c` and `d`: the coefficients. They are finite. `a` is not 0.

**Result:** Three real parts `re` and three imaginary parts `im` (unit of `x`). The real root comes first.

**It fails when:** a coefficient is not finite, `a` is 0, or the coefficients are so large that a bound is beyond the float range.

**Method:** It finds one real root in a bracket (`brent`), polishes it, divides the cubic by `(x - root)` and solves the quadratic that remains. A complex pair is refined against the whole cubic.

**More detail:** The bracket is `[-R, R]` with `R = 1 + max |coefficient / a|` (the Cauchy bound), and the cubic changes sign there.

**How it fits:** It calls [quadratic_roots](#quadratic_roots). Use [polynomial_roots](#polynomial_roots) for higher degrees.

```rust
use ricemath_roots::polynomial::cubic_roots;
let r = cubic_roots(1.0_f64, -6.0, 11.0, -6.0).unwrap();
let mut x = r.re;
x.sort_by(f64::total_cmp);
assert!((x[0] - 1.0).abs() < 1e-12 && (x[2] - 3.0).abs() < 1e-12);
```

**Sources:** Brent (1973), Algorithms for Minimization Without Derivatives, chapter 4, section 2, pages 48-51 (read directly; see-also). Method: `docs/methods/polynomial.md#cubic_roots`. Gap: no source read for the Cauchy bound, the Newton polish and the deflation; no derivation yet.

### polynomial_roots

**In plain words:** Finds all roots of a polynomial of any degree, real and complex, at the same time. Use it when the degree is 4 or more.

**Inputs:**
- `coefficients`: constant term first, at least 2 values, all finite. The last one is not 0.
- `roots`: the output, exactly `coefficients.len() - 1` values (unit of `x`).
- `work`: scratch memory with at least `polynomial_roots_work_len(degree)` values.
- `options`: only `max_iter` is used (a count, at least 1).

**Result:** The roots in `roots`, and the number of sweeps. Roots at 0 come last and are exact. Complex roots come as exact conjugate pairs.

**It fails when:** the lengths are wrong, a coefficient is not finite, the last coefficient is 0, `max_iter` is 0, or a root has not stopped after `max_iter` sweeps.

**Method:** Aberth-Ehrlich iteration. With `N_k = p(z_k) / p'(z_k)`, each root moves by `w_k = N_k / (1 - N_k * sum of 1 / (z_k - z_j))`. The start values lie on circles whose radii come from the upper convex hull of `(i, ln |c_i|)`. A root stops when `|p(z)|` is at or below `4 n eps` times the Horner sum of `|c_i| |z|^i`.

**More detail:** A double root has about half of the digits. The source is the article [Aberth method](https://en.wikipedia.org/wiki/Aberth_method).

**How it fits:** Use [polynomial_root_errors](#polynomial_root_errors) to see how far each root can be from the true root.

```rust
use ricemath_roots::Options;
use ricemath_roots::polynomial::{Complex, polynomial_roots, polynomial_roots_work_len};
let c = [2.0_f64, -3.0, 1.0]; // x^2 - 3x + 2
let mut roots = [Complex::new(0.0, 0.0); 2];
let mut work = [0.0; 9];
assert_eq!(work.len(), polynomial_roots_work_len(2));
polynomial_roots(&c, &mut roots, &mut work, &Options::default()).unwrap();
let mut re = [roots[0].re, roots[1].re];
re.sort_by(f64::total_cmp);
assert!((re[0] - 1.0).abs() < 1e-14 && (re[1] - 2.0).abs() < 1e-14);
```

**Sources:** Wikipedia contributors (n.d.), Aberth method (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); algorithm). Method: `docs/methods/polynomial.md#polynomial_roots`. Gap: the Aberth article was not read for the register and has no locator.

### polynomial_root_errors

**In plain words:** Gives, for each root, a bound for the distance to the nearest true root. Use it after `polynomial_roots`.

**Inputs:**
- `coefficients`: as for `polynomial_roots`.
- `roots`: the roots to check (`coefficients.len() - 1` values).
- `errors`: the output, the same length (unit of `x`).

**Result:** `n |p(z) / p'(z)|` for each root. It is 0 when `p(z)` is exactly 0 and infinite when `p'(z)` is 0.

**It fails when:** the lengths are wrong, a coefficient is not finite, or the last coefficient is 0.

**Method:** The sum of `1 / (z - root_i)` is `p'(z) / p(z)`, so the nearest root is at most `n |p(z) / p'(z)|` away.

**More detail:** The value is a bound for the true polynomial in exact arithmetic; the rounding of `p(z)` adds a small term.

**How it fits:** It takes the output of [polynomial_roots](#polynomial_roots).

```rust
use ricemath_roots::polynomial::{Complex, polynomial_root_errors};
let c = [2.0_f64, -3.0, 1.0];
let roots = [Complex::new(1.0, 0.0), Complex::new(2.0 + 1e-9, 0.0)];
let mut errors = [0.0; 2];
polynomial_root_errors(&c, &roots, &mut errors).unwrap();
assert_eq!(errors[0], 0.0);
assert!(errors[1] > 1e-9 && errors[1] < 3e-9);
```

**Sources:** algorithm, derived in the method page. Method: `docs/methods/polynomial.md#polynomial_root_errors`. Gap: no source read for the bound n |p/p'| and no derivation yet.

### polynomial_roots_work_len

**In plain words:** Tells you how long the `work` slice of `polynomial_roots` must be.

**Inputs:**
- `degree`: the degree of the polynomial (a count, 1 or more).

**Result:** `3 * (degree + 1)` values of the float type. It cannot fail.

**It fails when:** never.

**Method:** The start values need the logarithms of the coefficients, the hull indices and one flag for each root.

**More detail:** The work is the only memory besides your own slices.

**How it fits:** Make a slice of this length and give it to [polynomial_roots](#polynomial_roots).

```rust
assert_eq!(ricemath_roots::polynomial::polynomial_roots_work_len(4), 15);
```

**Sources:** definition, derived in the method page. Method: `docs/methods/polynomial.md#polynomial_roots_work_len`.

## Count and isolate the real roots of an integer polynomial

These functions are in the Rust module `ricemath_roots::sturm`. They give the exact number of distinct real roots of a polynomial with integer coefficients (`i64`, constant term first, degree at most 30) and one interval for each root, then refine each root. All work is in `i128` with checked operations: when a number does not fit, the error is `Overflow`, never a wrong count. Nothing is allocated. The coefficients have the unit of `p` divided by the unit of `x` to the power of the index; the roots and interval ends have the unit of `x`. Coefficients of type `f64` are not accepted yet.

### square_free_part

**In plain words:** Divides a polynomial by the gcd of itself and its derivative, so each root appears once.

**Inputs:**
- `c`: integer coefficients (`i64`), constant term first, degree 0 to 30, not all 0. `out`: at least `c.len()` `i128` values.

**Result:** The primitive integer coefficients of the square-free part in `out`, and its degree. The sign of the leading coefficient is kept.

**It fails when:** the polynomial is empty or zero, the degree is above 30, `out` is too short, or an `i128` operation overflows (`Overflow`).

**Method:** pseudo-remainder chain of `c` and `c'` (each remainder divided by the gcd of its coefficients), then exact division.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::square_free_part;
let mut out = [0i128; 4];
let d = square_free_part(&[2, -3, 0, 1], &mut out).unwrap(); // (x-1)^2 (x+2)
assert_eq!((d, &out[..3]), (2, &[-2, 1, 1][..]));
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#square_free_part`.

### has_multiple_root

**In plain words:** Tells if a polynomial has a repeated root.

**Inputs:**
- `c`: as for `square_free_part`.

**Result:** `true` when the gcd of `c` and `c'` has degree 1 or more.

**It fails when:** as for `square_free_part`.

**Method:** the gcd chain of `square_free_part`.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::has_multiple_root;
assert!(has_multiple_root(&[2, -3, 0, 1]).unwrap());
assert!(!has_multiple_root(&[-2, 0, 1]).unwrap());
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#has_multiple_root`.

### sturm_sequence

**In plain words:** Builds the Sturm sequence of the square-free part of a polynomial.

**Inputs:**
- `c`: as for `square_free_part`. `seq_out`: 31 members of 31 `i128` values.

**Result:** The number of members written to `seq_out` (`P0 = P`, `P1 = P'`, then minus the remainders, each divided by the positive gcd of its coefficients).

**It fails when:** as for `square_free_part`.

**Method:** Sturm's theorem; remainders by pseudo-division with the sign of `lc^(n-m+1)` kept.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::sturm_sequence;
let mut seq = [[0i128; 31]; 31];
assert_eq!(sturm_sequence(&[-2, 0, 1], &mut seq).unwrap(), 3);
```

**Sources:** Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also). Method: `docs/methods/sturm.md#sturm_sequence`.

### count_real_roots

**In plain words:** Counts the distinct real roots of a polynomial exactly.

**Inputs:**
- `c`: as for `square_free_part`.

**Result:** `V(-infinity) - V(+infinity)`, the number of distinct real roots.

**It fails when:** as for `square_free_part`. An overflow gives `Overflow`, never a wrong count.

**Method:** Sturm's theorem on the square-free part.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::count_real_roots;
assert_eq!(count_real_roots(&[1, -3, 0, 1]).unwrap(), 3);
assert_eq!(count_real_roots(&[1, 0, 0, 0, 1]).unwrap(), 0);
```

**Sources:** Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also). Method: `docs/methods/sturm.md#count_real_roots`.

### count_real_roots_rational

**In plain words:** Counts the distinct real roots of a polynomial with rational coefficients.

**Inputs:**
- `num` and `den`: numerators and denominators (`i64`), same length, no denominator 0.

**Result:** As `count_real_roots`, after multiplying by the lcm of the denominators.

**It fails when:** as for `count_real_roots`, and a zero denominator or different lengths.

**Method:** scaling by the lcm, then Sturm's theorem.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::count_real_roots_rational;
assert_eq!(count_real_roots_rational(&[-1, 0, 1], &[4, 1, 1]).unwrap(), 2); // x^2 - 1/4
```

**Sources:** same method as `count_real_roots`.

### count_real_roots_in

**In plain words:** Counts the distinct real roots in a half-open interval `(a, b]`.

**Inputs:**
- `c`: as before. `a_num/a_den` and `b_num/b_den`: the ends (unit of `x`), `a < b`, denominators not 0.

**Result:** `V(a) - V(b)`. The values at `p/q` are the exact integer sums of `c_k p^k q^(n-k)`.

**It fails when:** as for `count_real_roots`, `a >= b`, or a zero denominator.

**Method:** Sturm's theorem with exact signs at rational points.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::count_real_roots_in;
assert_eq!(count_real_roots_in(&[-2, 0, 1], 0, 1, 2, 1).unwrap(), 1); // sqrt 2 in (0, 2]
```

**Sources:** Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also). Method: `docs/methods/sturm.md#count_real_roots_in`.

### count_real_roots_in_rational

**In plain words:** Counts the distinct real roots in `(a, b]` for rational coefficients.

**Inputs:**
- As `count_real_roots_in` and `count_real_roots_rational`.

**Result:** The count.

**It fails when:** as for both.

**Method:** as for both.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::count_real_roots_in_rational;
assert_eq!(count_real_roots_in_rational(&[-1, 0, 1], &[4, 1, 1], 0, 1, 1, 1).unwrap(), 1);
```

**Sources:** same method as `count_real_roots_in`.

### count_positive_roots

**In plain words:** Counts the distinct roots in `(0, +infinity)`.

**Inputs:**
- `c`: as before.

**Result:** `V(0) - V(+infinity)`.

**It fails when:** as for `count_real_roots`.

**Method:** Sturm's theorem.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::count_positive_roots;
assert_eq!(count_positive_roots(&[1, -3, 0, 1]).unwrap(), 2);
```

**Sources:** Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also). Method: `docs/methods/sturm.md#count_positive_roots`.

### count_negative_roots

**In plain words:** Counts the distinct roots in `(-infinity, 0)`.

**Inputs:**
- `c`: as before.

**Result:** The count; a root at 0 is not counted.

**It fails when:** as for `count_real_roots`.

**Method:** Sturm's theorem.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::count_negative_roots;
assert_eq!(count_negative_roots(&[1, -3, 0, 1]).unwrap(), 1);
```

**Sources:** Wikipedia contributors (n.d.), Sturm's theorem (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); see-also). Method: `docs/methods/sturm.md#count_negative_roots`.

### sign_changes

**In plain words:** Counts the sign changes of the coefficients (rule of Descartes).

**Inputs:**
- `c`: coefficients (`i64`), any length; zeros are dropped.

**Result:** An upper bound of the number of positive roots (with multiplicity), with the same parity. It never fails.

**It fails when:** never.

**Method:** Descartes' rule of signs (from memory, not read).

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::sign_changes;
assert_eq!(sign_changes(&[1, -3, 0, 1]), 2);
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#sign_changes`.

### root_bound

**In plain words:** Gives a bound for the size of all roots.

**Inputs:**
- `c`: as for `square_free_part`.

**Result:** `1 + max |c_k / c_n|` (unit of `x`): every root has `|x|` below it.

**It fails when:** as for `square_free_part`.

**Method:** the Cauchy bound (from memory, not read).

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::root_bound;
assert_eq!(root_bound(&[1, -3, 0, 1]).unwrap(), 4.0);
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#root_bound`.

### isolate_real_roots

**In plain words:** Finds one interval for each distinct real root, in rising order.

**Inputs:**
- `c`: as before. `intervals_out`: at least as many pairs as there are roots (at most 30).

**Result:** The number of roots. Each pair `(lo, hi)` is an interval `(lo, hi]` with one root; a root at a dyadic point that ends an interval is the point interval `(x, x)`.

**It fails when:** as for `count_real_roots`, or `intervals_out` is too short. Close roots of a high degree can give `Overflow`.

**Method:** start with `(-B, B]`, `B` the next power of two above `root_bound`; halve at dyadic points with exact counts.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::isolate_real_roots;
let mut iv = [(0.0, 0.0); 2];
assert_eq!(isolate_real_roots(&[-2, 0, 1], &mut iv).unwrap(), 2);
assert!(iv[1].0 < 1.4142 && 1.4142 < iv[1].1);
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#isolate_real_roots`.

### refine_real_roots

**In plain words:** Refines isolating intervals to roots.

**Inputs:**
- `c`: as before. `intervals`: pairs from `isolate_real_roots`. `tolerance`: absolute width (unit of `x`), at least 0. `roots_out`: one `RefinedRoot` for each interval.

**Result:** The number of roots; each has `root` and the reached `width`.

**It fails when:** `roots_out` is too short, `tolerance` is NaN or negative, an interval has no sign change, or as for `square_free_part`.

**Method:** Brent's method on the `f64` Horner value of the square-free part.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::{isolate_real_roots, refine_real_roots, RefinedRoot};
let c = [-2i64, 0, 1];
let mut iv = [(0.0, 0.0); 2];
isolate_real_roots(&c, &mut iv).unwrap();
let mut r = [RefinedRoot { root: 0.0, width: 0.0 }; 2];
refine_real_roots(&c, &iv, 0.0, &mut r).unwrap();
assert!((r[1].root - 2f64.sqrt()).abs() < 1e-15);
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#refine_real_roots`.

### real_roots

**In plain words:** Finds all distinct real roots of an integer polynomial with a proof of their count.

**Inputs:**
- `c`: as before. `roots_out`: at least as many `RefinedRoot` as there are roots (at most 30).

**Result:** The number of roots, in rising order, each with its width.

**It fails when:** as for `isolate_real_roots` and `refine_real_roots`.

**Method:** `isolate_real_roots`, then `refine_real_roots` with tolerance 0.

**More detail:** See [Sturm's theorem](https://en.wikipedia.org/wiki/Sturm%27s_theorem).

**How it fits:** Use [real_roots](#real_roots) for all steps at once, or [count_real_roots](#count_real_roots) to only count.

```rust
use ricemath_roots::sturm::{real_roots, RefinedRoot};
let mut r = [RefinedRoot { root: 0.0, width: 0.0 }; 3];
assert_eq!(real_roots(&[1, -3, 0, 1], &mut r).unwrap(), 3);
assert!((r[1].root - 0.347_296_355_333_860_7).abs() < 1e-15);
```

**Sources:** derived, derived in the method page. Method: `docs/methods/sturm.md#real_roots`.

## Count the real roots from other languages

JavaScript and WebAssembly (`countRealRoots`, `realRoots` and the others) have 12 functions: all of the module except `sturm_sequence` and `square_free_part`, whose results are 128-bit integers. They take `BigInt` or safe integers; `RootsError` with the code `overflow` for `Overflow`. Example: `roots.countRealRoots([-6, 11, -6, 1])` gives `3`.

Go has all 14 functions as a native port (`CountRealRoots` and the others, in `go/sturm.go`; the results use `[]*big.Int` for the 128-bit values and the error `*OverflowError`). Example: `roots.CountRealRoots([]int64{1, -3, 0, 1})` gives `3`.

Ada has all 14 functions as a native port, in the package `Ricemath_Roots.Sturm` (`Count_Real_Roots`, `Real_Roots` and the others; results in an `Outcome` record, `Status = Overflow` for `Overflow`). Example: `Count_Real_Roots ((1, -3, 0, 1), R)` gives `R.Count = 3`. The Excel add-in has 12 functions (`ROOTS.COUNT_REAL_ROOTS`, `ROOTS.REAL_ROOTS` and 10 more); the coefficients are a row of whole numbers, constant term first. Example: `1`, `-3`, `0`, `1` in `A1:D1` and `=ROOTS.COUNT_REAL_ROOTS(A1:D1)` shows `3`. `sturm_sequence` and `square_free_part` have no Excel form: a cell cannot hold a 128-bit result.

The functions of the section above are in the C library, with the status 8 `RM_ROOTS_OVERFLOW` for `Overflow`, and in Python (ctypes), C#, Java, Perl, Fortran, MATLAB, Octave, R and COBOL. They take the coefficients as an `int64` array. `sturm_sequence` and `square_free_part` are only in Rust: their results are 128-bit integers. There is no Excel XLL folder yet, so Excel does not have them. See [the C page](../c-api.md), [the Python page](../python.md), [the Perl page](../perl.md), [the MATLAB page](../matlab.md), [the R page](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) and [the COBOL page](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md).


## Settings

`Options` holds the tolerances and the step limit that every solver uses. `Options::default` gives safe values. Change a field after that.

### Options::default

**In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.

**Inputs:**
- None.

**Result:** An `Options` value with `xtol` = 2e-12 (unit U), `rtol` = 4 times the machine epsilon of the number type (dimensionless) and `max_iter` = 100.

**It fails when:** It does not fail.

**Method:** It returns fixed values.

**More detail:** `Options` holds three numbers that every solver reads. The defaults are `xtol` = 2e-12, `rtol` = 4 times the [machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon) of the number type, and `max_iter` = 100. They are the defaults of SciPy's `brentq`. The result is a plain value that you can change field by field.

**How it fits:** Pass the result to any solver, such as [brent](#brent). Call [Options::validate](#optionsvalidate) after you change a field.

### Options::tolerance

**In plain words:** Tells you how narrow the final interval must be at a given point. Use it when you want to compare an answer with the tolerance.

**Inputs:**
- `x`: the estimate (unit U). It is finite.

**Result:** The allowed width (unit U): `xtol` plus `rtol` times the absolute value of `x`.

**It fails when:** It does not check the settings. It can overflow when the numbers are very large.

**Method:** One sum and one product.

**More detail:** The solvers stop when the final interval is not wider than `xtol + rtol * |x|`. The first part is an absolute allowance and the second part grows with the size of the answer, like a [relative error](https://en.wikipedia.org/wiki/Approximation_error). This function gives that number for one `x`. It is a limit on the width of the interval, not on the function value.

**How it fits:** [Options::converged](#optionsconverged) compares an interval with this number. Call [Options::validate](#optionsvalidate) first when you changed a field.

**Sources:** definition, derived in the method page. Method: `docs/methods/options.md#optionstolerance`.

### Options::converged

**In plain words:** Tells you if an interval is narrow enough. Use it when you want to test a bracket by yourself.

**Inputs:**
- `a` and `b`: the ends of the interval (unit U). Both are finite. You can give them in any order.
- `x`: the estimate (unit U). It is finite.

**Result:** `true` when the width of the interval is at most the tolerance at `x`; otherwise `false`.

**It fails when:** It does not fail. A very wide interval can overflow the width.

**Method:** It compares the width with `Options::tolerance`.

**More detail:** The function computes `|b - a|` and compares it with the tolerance at `x`. It does not call your function and does not check for a sign change. The solvers use the same rule to stop with the reason `Tolerance`.

**How it fits:** It uses [Options::tolerance](#optionstolerance). Call [Options::validate](#optionsvalidate) first when you changed a field.

**Sources:** definition, derived in the method page. Method: `docs/methods/options.md#optionsconverged`.

### Options::validate

**In plain words:** Checks that your settings make sense. Use it after you change a field.

**Inputs:**
- The settings: `xtol` and `rtol` are finite and at least 0, and `max_iter` is at least 1.

**Result:** Nothing, when the settings are valid.

**It fails when:** `xtol` or `rtol` is negative, NaN or infinite, or `max_iter` is 0. It reports the first wrong field, in that order.

**Method:** It tests each field.

**More detail:** A solver also checks the options when it starts and gives an `InvalidInput` error for a wrong field. This function lets you find the problem earlier. It tests `xtol`, then `rtol`, then `max_iter`, and it reports the first wrong field. A tolerance of exactly 0 is valid, but a solver may then stop only when the two ends are neighbouring floats.

**How it fits:** Call it after you change a field of [Options::default](#optionsdefault) and before you call a solver such as [brent](#brent).

**Sources:** definition, derived in the method page. Method: `docs/methods/options.md#optionsvalidate`.

## Many roots at once

These functions solve many intervals in one call. Each interval gives the same bits as the single function. They are in the `batch` module.

### bisect_batch

**In plain words:** Solves many intervals with bisection in one call. Use it when you have many similar problems.

**Inputs:**
- `f`: your function for a group of points. It takes `first` (the index of the first point), the list of points `xs` (unit U) and a list `values` (unit V) that it must fill. `xs` holds at most 64 points. A point of a finished interval can be 0; ignore its value.
- `a` and `b`: lists of the interval ends (unit U). Both have the same length as `out`.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.
- `out`: a list of results, one for each interval. The function writes into it.

**Result:** Nothing, when the call runs. Each place of `out` holds the result of one interval, the same as the single function gives.

**It fails when:** the lists `a`, `b` and `out` have different lengths (then `f` is not called). An interval can also fail, with the same causes as the single function; that error goes into its place in `out`.

**Method:** Bisection on each interval.

**More detail:** Each interval is called a lane. The function gives for each lane the same bits as [bisect](#bisect) gives alone. Your function `f` gets a group of at most 64 points at a time (the constant `BATCH_CHUNK`) and fills in all the values for the group. The same `Options` apply to every lane. [SIMD](https://en.wikipedia.org/wiki/SIMD) code can speed this up when the optional `simd` feature is on.

**How it fits:** Use [bisect](#bisect) for one interval. [chandrupatla_batch](#chandrupatla_batch) does the same with a faster method, and [batch_kernel](#batch_kernel) tells which code path runs.

**Sources:** same method as `bisect`.

### chandrupatla_batch

**In plain words:** Solves many intervals with Chandrupatla's method in one call. Use it when you have many similar problems and the functions are smooth.

**Inputs:**
- `f`: your function for a group of points. It takes `first` (the index of the first point), the list of points `xs` (unit U) and a list `values` (unit V) that it must fill. `xs` holds at most 64 points. A point of a finished interval can be 0; ignore its value.
- `a` and `b`: lists of the interval ends (unit U). Both have the same length as `out`.
- `options`: the settings (see `Options::default`). `xtol` and `rtol` are finite and at least 0. `max_iter` is a count and is at least 1.
- `out`: a list of results, one for each interval. The function writes into it.

**Result:** Nothing, when the call runs. Each place of `out` holds the result of one interval, the same as the single function gives.

**It fails when:** the lists `a`, `b` and `out` have different lengths (then `f` is not called). An interval can also fail, with the same causes as the single function; that error goes into its place in `out`.

**Method:** Chandrupatla's method on each interval.

**More detail:** Each lane gets the same bits as [chandrupatla](#chandrupatla) gives alone. Your function `f` gets a group of at most 64 points at a time and fills in the values for the group. A lane that has finished gets the point 0 and its value is ignored. The method is [Chandrupatla's method](https://en.wikipedia.org/wiki/Chandrupatla%27s_method).

**How it fits:** Use [chandrupatla](#chandrupatla) for one interval. [bisect_batch](#bisect_batch) uses plain halving, and [batch_kernel](#batch_kernel) tells which code path runs.

**Sources:** same method as `chandrupatla`. Gap: same method as chandrupatla, which has no read source.

### batch_kernel

**In plain words:** Tells you which code the batch functions use on your computer. Use it when you want to know if a faster code path is on.

**Inputs:**
- None.

**Result:** A name: `scalar`, `x86-64-v3 avx2` or `aarch64 neon`.

**It fails when:** It does not fail. Without the optional `simd` feature the name is always `scalar`.

**Method:** It reads the code path that was selected.

**More detail:** The batch functions can run on a scalar code path or on a [SIMD](https://en.wikipedia.org/wiki/SIMD) path. The name `x86-64-v3 avx2` stands for the [AVX2](https://en.wikipedia.org/wiki/Advanced_Vector_Extensions) instructions of x86-64 processors. The name `aarch64 neon` stands for the <abbr title="The vector instruction set of 64-bit Arm processors.">NEON</abbr> instructions of 64-bit Arm processors. The result does not change the numbers: each lane gives the same bits on every path. It only tells you which code ran.

**How it fits:** It reports on [bisect_batch](#bisect_batch) and [chandrupatla_batch](#chandrupatla_batch). It does not take part in any solve.

**Sources:** definition, derived in the method page. Method: `docs/methods/batch.md#batch_kernel`.

## Systems of equations

These functions are in the module `ricemath_roots::system`, not at the crate root. They solve `n` equations with `n` unknowns, `1 <= n <= 50`. You give the work memory: a slice of `work_len(n)` numbers.

**Other languages:** Go (`SolveSystem`, `SolveSystemWithJacobian`, generic over `float32` and `float64`, a native port), Ada (`Solve_System`, `Solve_System_With_Jacobian`, a native port, `Float` and `Long_Float`), JavaScript and TypeScript (`solveSystem`, `solveSystemWithJacobian`, double precision only), C (`rm_roots_solve_system`, `rm_roots_solve_system_with_jacobian`, with `_f32` twins), Python (`solve_system`, `solve_system_with_jacobian`, with `_f32` twins, over the C library), C# (`Roots.SolveSystem`, `Roots.SolveSystemWithJacobian`), Fortran (the same names as C), Java (`Roots.solveSystem`, `Roots.solveSystemWithJacobian`, float overloads), Perl (`solve_system`, `solve_system_with_jacobian`, with `_f32` twins) and R (`roots_solve_system`, `roots_solve_system_with_jacobian`, `single = TRUE`) have these functions. MATLAB and Octave (`ricemath.roots.solve_system`, `ricemath.roots.solve_system_with_jacobian`, double precision only) have them too. COBOL does not have them yet. The Excel add-in cannot have them: a cell cannot hold a callback, and [the Excel page](../excel.md) says so. The compiled Python module (pyo3) does not have them: Python uses the C library for them.

### solve_system

**In plain words:** Finds the point where several equations are all zero at the same time. Use it when you have a few unknowns and no formula for the slopes.

**Inputs:**
- `f`: your function. It takes the point `x` (unit U for each unknown) and fills the slice `out` with the `n` residuals (unit V). It returns `false` when the point is not allowed.
- `x`: the first guess (unit U), `n` finite numbers. It receives the result.
- `options`: `SystemOptions::default()` or your own: `f_tol` and `x_tol` (finite, at least 0), `max_evals` (at least 1), and optional `scale` and `step` (`n` finite numbers above 0).
- `work`: `work_len(n)` numbers of memory.

**Result:** The root (unit U), the residual there (unit V), the number of steps, the number of calls of `f`, an estimate of the condition of the Jacobian, and the reason that the search stopped: `Residual`, `Step`, `NoProgress` (the point may be a local minimum of the residual and no root) or `EvaluationLimit`.

**It fails when:** `n` is 0 or above 50; `work` is too short; the start point is not finite or not allowed; an option is not valid; `f` returns NaN or an infinite value at the start or in a difference step.

**Method:** Powell's dogleg step with Broyden updates, and a forward difference Jacobian solved by QR with column pivoting. Near a root where the Jacobian is singular, such as the Powell singular function, the search is slow.

**More detail:** Each step is a mix of the Newton step and the steepest descent step, inside a trust radius that grows and shrinks with the success of the last step. A [Broyden update](https://en.wikipedia.org/wiki/Broyden%27s_method) saves calls of `f`. Example: `x^2 + y^2 = 4` and `x y = 1` from `(2, 0.5)` gives `x = 1.93185...` and `y = 0.51763...`.

```rust
use ricemath_roots::system::{solve_system, work_len, SystemOptions};
let mut x = [2.0_f64, 0.5];
let mut work = vec![0.0_f64; work_len(2)];
let r = solve_system(
    |x: &[f64], out: &mut [f64]| {
        out[0] = x[0] * x[0] + x[1] * x[1] - 4.0;
        out[1] = x[0] * x[1] - 1.0;
        true
    },
    &mut x,
    &SystemOptions::default(),
    &mut work,
)
.unwrap();
assert!(r.residual < 1e-9);
```

**How it fits:** Use [solve_system_with_jacobian](#solve_system_with_jacobian) when you can give the slopes. For one equation with one unknown use [brent](#brent) or [newton](#newton).

**Sources:** ricemath-roots project (2026), Plan and task texts of the project (domains/num-numerics-core.md and the seed brief) (not read; taken from Plan and task texts of the project (domains/num-numerics-core.md and the seed brief); algorithm). Method: `docs/methods/system.md#solve_system`. Gap: Powell's hybrid method and Householder QR were not read; the method text of the task is the only source.

### solve_system_with_jacobian

**In plain words:** The same as solve_system, for the case that you can write the slopes of all equations.

**Inputs:**
- `f`, `x`, `options` and `work`: as for solve_system. `step` is not used.
- `jac`: your function for the slopes. It takes the point `x` and fills the row-major `n * n` slice `out` with `out[i * n + j]` = the slope of equation `i` with respect to unknown `j` (unit V per U). It returns `false` when the point is not allowed.

**Result:** The same as solve_system. The calls of `jac` are counted in `jacobian_evaluations`.

**It fails when:** the cases of solve_system apply, or `jac` refuses a point, or it gives a NaN or infinite slope.

**Method:** The same as solve_system, without difference steps.

**More detail:** With an exact Jacobian a linear system needs one Newton step. The module `docs/expansion/systems-of-equations.md` of the repository has the signatures and the measured accuracy.

```rust
use ricemath_roots::system::{solve_system_with_jacobian, work_len, SystemOptions};
let mut x = [1.0_f64, 1.0];
let mut work = vec![0.0_f64; work_len(2)];
let r = solve_system_with_jacobian(
    |x: &[f64], out: &mut [f64]| {
        out[0] = x[0] * x[0] + x[1] * x[1] - 4.0;
        out[1] = x[0] * x[1] - 1.0;
        true
    },
    |x: &[f64], out: &mut [f64]| {
        out.copy_from_slice(&[2.0 * x[0], 2.0 * x[1], x[1], x[0]]);
        true
    },
    &mut x,
    &SystemOptions::default(),
    &mut work,
)
.unwrap();
assert!(r.residual < 1e-9);
```

**How it fits:** It saves the `n` calls of `f` for each difference Jacobian of [solve_system](#solve_system).

**Sources:** same method as `solve_system`. Gap: same method as solve_system, which has no read source.

## Roots that depend on a parameter

Use this function when your problem has a parameter and you also want to know how the root changes with it.

### attach_derivative

**In plain words:** Tells you how a root moves when a parameter moves. Use it after you solve a problem with plain numbers.

**Inputs:**
- `root`: the root that you found (unit U). It is finite.
- `residual`: the value of `f(root, p)` that you calculate with the root as a constant and the parameters as dual numbers (unit V).
- `slope`: the slope `df/dx` at the root (unit V per U). It is finite and not 0.

**Result:** A dual number with the value of `root` and the derivatives of the root with respect to the parameters. Each one is minus the residual part divided by the slope.

**It fails when:** it gives no result (`None`) when `root`, the residual value or `slope` is not finite, or when `slope` is 0. A multiple root has slope 0. The function does not check that the residual is small. You must do that.

**Method:** The implicit function rule.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**More detail:** Solvers work with plain numbers, so their path does not carry derivatives. The [implicit function rule](https://en.wikipedia.org/wiki/Implicit_function_theorem) gives them afterwards. If `f(x, p) = 0` defines the root `x` for the parameter `p`, then `dx/dp = -(df/dp) / (df/dx)` at the root. The library takes `df/dp` from the dual part of the residual and `df/dx` from `slope`. The value of the result has exactly the bits of `root`. Example: for `x^2 - p = 0` at `p = 4`, the root is 2 and the derivative is 0.25. The residual part is [dual-number](https://en.wikipedia.org/wiki/Dual_number) data, a way of [automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation).

**How it fits:** Call a solver such as [brent](#brent) first, then call this once for each solved root. It cannot say if the residual is small, so check that yourself.

**Sources:** derived, derived in the method page. Method: `docs/methods/implicit.md#attach_derivative`.

## WebAssembly module selection

JavaScript and TypeScript users call `load(source?, options?)` to get the `f64`
and `f32` solvers. Sources are module bytes or compiled WebAssembly modules; they
have no physical units. An optional `simdSource` supplies a second build.
`simd: 'auto'` selects it only when `WebAssembly.validate()` accepts SIMD128.
`simd: 'off'` forces the normal source. `simd: 'on'` requires a candidate and SIMD128
support. Invalid options throw `TypeError`, unsupported forced SIMD128 throws
`Error`, and invalid modules throw WebAssembly errors. With no arguments, `load()`
loads the package's normal build. Both builds give the same result bits.

This example solves the dimensionless function `f(x) = x`. The gate checks its
printed output in the [JavaScript examples](../../wasm/js/README.md).

```js
import { load } from '@ricemath/roots';
const roots = await load(undefined, { simd: 'off' });
console.log(roots.f64.bisect(x => x, -1, 1).root);
// => 0
```

The package keeps one build because the [SIMD128 measurements](../benchmarks.md#webassembly-simd128-pilot)
did not reach the 1.2x threshold.
