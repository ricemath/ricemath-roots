# roots, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/roots.svg)](https://pkg.go.dev/ricemath.com/roots)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. This page is for Go. The same functions exist in other languages: use the Languages line above.

`roots` is the Go module `ricemath.com/roots`. It works with `float32` and `float64`.
It is written in pure Go.

## Install

```sh
go get ricemath.com/roots@latest
```

- Go version: 1.24 or later.
- Platforms: all platforms that Go supports. The module needs no cgo and no other module.
- Import line: `import "ricemath.com/roots"`. The package name is `roots`.

## Quick start

The first program gets a result. It finds the root of `x*x - 2` in the interval from 0 to 2.

```go
package main

import (
	"fmt"

	"ricemath.com/roots"
)

func main() {
	f := func(x float64) float64 { return x*x - 2 }
	r, err := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("root %.10g\n", r.Root)
	fmt.Printf("stop %v\n", r.Stop)
	fmt.Printf("counted %t\n", r.Iterations > 0 && r.Evaluations > 0)
}
```

```text
root 1.414213562
stop Tolerance
counted true
```

The second program shows an error. The interval 3 to 4 has no sign change, so `Brent` gives an error.

```go
package main

import (
	"errors"
	"fmt"

	"ricemath.com/roots"
)

func main() {
	f := func(x float64) float64 { return x*x - 2 }
	_, err := roots.Brent(f, 3, 4, roots.DefaultOptions[float64]())
	fmt.Println(errors.Is(err, roots.ErrNoSignChange))
	var nsc *roots.NoSignChangeError[float64]
	if errors.As(err, &nsc) {
		fmt.Printf("f(%g) = %g, f(%g) = %g\n", nsc.Lo, nsc.FLo, nsc.Hi, nsc.FHi)
	}
	fmt.Println(err)
}
```

```text
true
f(3) = 7, f(4) = 14
no sign change in the bracket [3, 4]: f(lo) = 7, f(hi) = 14
```

## Functions

In this page, U is the unit of the input `x`, and V is the unit of the output `f(x)`. The library does not check units.
Each function has its own section below. Click a name in the table to go there.

| Name | Use |
|---|---|
| [`Bisect`](#bisect) | Finds a root by cutting the interval in half again and again. |
| [`Brent`](#brent) | Finds a root in an interval quickly and safely. |
| [`TOMS748`](#toms748) | Finds a root in an interval with few calls of your function. |
| [`Chandrupatla`](#chandrupatla) | Finds a root in an interval with a good mix of speed and safety. |
| [`ITP`](#itp) | Finds a root in an interval and bounds the work that it needs. |
| [`Ridders`](#ridders) | Finds a root in an interval with a smooth, steady search. |
| [`Newton`](#newton) | Finds a root when you can also give the slope of the function. |
| [`Halley`](#halley) | Finds a root when you can give the slope and the slope of the slope. |
| [`ExpandBracket`](#expandbracket) | Looks for an interval with a sign change when you only know a place to start. |
| [`DefaultOptions`](#defaultoptions) | Gives you the standard settings. |
| [`Options.Tolerance`](#optionstolerance) | Tells you how narrow the final interval must be at a given point. |
| [`Options.Converged`](#optionsconverged) | Tells you if an interval is narrow enough. |
| [`Options.Validate`](#optionsvalidate) | Checks that your settings make sense. |
| [`SolveSystem`](#solvesystem) | Finds the root of a small system of equations; the slopes are found by differences. |
| [`SolveSystemWithJacobian`](#solvesystemwithjacobian) | The same, and you give the Jacobian. |

Not in this language: AttachDerivative, BisectBatch, ChandrupatlaBatch, BatchKernel.
The Go module has no batch functions and no function that gives the derivative of a root.

The types `Root`, `Bracket`, `Stop`, `Options` and `Float` are explained in the sections that use them, and in the Number types section.

**Find a root in an interval.** These functions need an interval with a sign change. They never leave the interval. They need no derivative. Pick `Brent` when you do not know which one to use.

### `Bisect`

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:** `func Bisect[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.Bisect[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. Any order. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end is not finite, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** Bisection: it halves the interval and keeps the half with the sign change.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.Bisect(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 40 iterations, 42 calls
```

### `Brent`

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:** `func Brent[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.Brent[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. Any order. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end is not finite, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.Brent(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 16 iterations, 18 calls
```

### `TOMS748`

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:** `func TOMS748[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.TOMS748[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. Any order. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end is not finite, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.TOMS748(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 4 iterations, 11 calls
```

### `Chandrupatla`

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:** `func Chandrupatla[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.Chandrupatla[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. Any order. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end is not finite, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.Chandrupatla(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 7 iterations, 9 calls
```

### `ITP`

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:** `func ITP[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.ITP[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. Any order. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end is not finite, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.ITP(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 9 iterations, 11 calls
```

### `Ridders`

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:** `func Ridders[T Float](f func(T) T, a, b T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.Ridders[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. Any order. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end is not finite, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
r, err := roots.Ridders(f, 0, 2, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 6 iterations, 14 calls
```

**Find a root with derivatives.** These functions are fast when you know the slope of your function. When a derivative step is not safe, they use bisection instead. A zero or infinite derivative is not an error.

### `Newton`

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:** `func Newton[T Float](f func(T) (T, T), a, b, x0 T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.Newton[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) (T, T)` | U in; V and V per U out | Your function. It returns `f(x)` and the slope `f'(x)`. | The value must be finite. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. `f` must change sign between them. |
  | `x0` | `T` | U | The first guess. | Finite and inside the closed interval. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end or `x0` is not finite, `x0` is outside the interval, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.
- **Example:**

```go
f := func(x float64) (float64, float64) { return x*x - 2, 2 * x }
r, err := roots.Newton(f, 0, 2, 1, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 36 iterations, 38 calls
```

### `Halley`

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:** `func Halley[T Float](f func(T) (T, T, T), a, b, x0 T, opts Options[T]) (Root[T], error)`
  Single precision: use `float32` values, or write `roots.Halley[float32]`. Then the result is a `Root[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) (T, T, T)` | U in; V, V per U and V per U squared out | Your function. It returns `f(x)`, `f'(x)` and `f''(x)`. | The value must be finite. |
  | `a`, `b` | `T` | U | The two ends of the interval. | Both are finite. `f` must change sign between them. |
  | `x0` | `T` | U | The first guess. | Finite and inside the closed interval. |
  | `opts` | `Options[T]` | none | The settings. Get them from `DefaultOptions`. | `Xtol` and `Rtol` are finite and at least 0. `MaxIter` is at least 1. |
- **Result:** A `Root[T]` (and an `error`). Fields:
  - `Root` (`T`, unit U): the root.
  - `Value` (`T`, unit V): the function value at `Root`.
  - `Bracket` (`[2]T`, unit U): the final interval `{lo, hi}`. It can be wider after `StopExactZero`.
  - `Iterations` (`uint32`): the number of rounds.
  - `Evaluations` (`uint32`): the number of calls of `f`.
  - `Stop` (`Stop`): why the search stopped: `StopExactZero`, `StopTolerance` or `StopNoProgress`.
    `Stop.String()` gives `ExactZero`, `Tolerance` or `NoProgress`.
- **Errors:**
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: `f(a)` and `f(b)` have the same sign and neither is 0. Correct it: Give an interval with a sign change. `ExpandBracket` can find one.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: An end or `x0` is not finite, `x0` is outside the interval, or an option is not valid. `Reason` names the cause. Correct it: Correct the argument that `Reason` names.
  - `ErrIterationLimit` (`*IterationLimitError[T]`). Cause: The search used `MaxIter` rounds before it met the tolerance. The error holds `Best`, `Bracket`, `Iterations` and `Evaluations`. Correct it: Raise `MaxIter` or make the tolerance larger.
- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.
- **Example:**

```go
f := func(x float64) (float64, float64, float64) { return x*x - 2, 2 * x, 2 }
r, err := roots.Halley(f, 0, 2, 1, roots.DefaultOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("root %.10g, %d iterations, %d calls\n", r.Root, r.Iterations, r.Evaluations)
```

```text
root 1.414213562, 8 iterations, 10 calls
```

**Find an interval.** Use this function when you have no interval yet.

### `ExpandBracket`

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:** `func ExpandBracket[T Float](f func(T) T, a, b, factor T, maxSteps uint32) (Bracket[T], error)`
  Single precision: use `float32` values, or write `roots.ExpandBracket[float32]`.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(T) T` | U in, V out | Your function. | It must return a finite number. |
  | `a`, `b` | `T` | U | The start interval. | Both are finite. Any order. |
  | `factor` | `T` | none | How much the width grows at each step. 2 doubles it. | Finite and greater than 1. |
  | `maxSteps` | `uint32` | count | The largest number of widening steps. | Can be 0. Then only the start interval is checked. |
- **Result:** A `Bracket[T]` (and an `error`). Fields:
  - `Lo`, `Hi` (`T`, unit U): the ends. Give them to a solver.
  - `FLo`, `FHi` (`T`, unit V): the function values at `Lo` and `Hi`.
  - `Evaluations` (`uint32`): the number of calls of `f`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: `factor` is not finite or not greater than 1, or an end is not finite (also after a widening that overflows). Correct it: Correct the argument that `Reason` names.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at `X`. Correct it: Make `f` return a finite number inside the interval.
  - `ErrNoSignChange` (`*NoSignChangeError[T]`). Cause: No zero and no sign change appeared within `maxSteps` steps. Correct it: Raise `maxSteps` or `factor`, or change the start interval.
- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.
- **Example:**

```go
f := func(x float64) float64 { return x*x - 2 }
b, err := roots.ExpandBracket(f, 2, 3, 2, 10)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("[%g, %g] after %d calls\n", b.Lo, b.Hi, b.Evaluations)
```

```text
[0.5, 4.5] after 6 calls
```

**Settings.** `Options` holds the tolerances and the step limit that every solver uses. `DefaultOptions` gives safe values. Change a field after that.

### `DefaultOptions`

- **In plain words:** Gives you the standard settings. Use it when you have no special need. You can change one field after that.

- **Call:** `func DefaultOptions[T Float]() Options[T]`
  Single precision: `roots.DefaultOptions[float32]()`.
- **Inputs:** none
- **Result:** An `Options[T]` with `Xtol` = 2e-12 (unit U), `Rtol` = 4 times the machine epsilon of `T` (no unit) and `MaxIter` = 100. Change a field after that.
- **Errors:** none. It does not fail.
- **Method:** It returns fixed values.
- **Example:**

```go
o := roots.DefaultOptions[float64]()
fmt.Println(o.Xtol, o.Rtol, o.MaxIter)
s := roots.DefaultOptions[float32]()
fmt.Println(s.Xtol, s.Rtol, s.MaxIter)
```

```text
2e-12 8.881784197001252e-16 100
2e-12 4.7683716e-07 100
```

### `Options.Tolerance`

- **In plain words:** Tells you how narrow the final interval must be at a given point. Use it when you want to compare an answer with the tolerance.

- **Call:** `func (o Options[T]) Tolerance(x T) T`
  Single precision: the method works on `Options[float32]` in the same way.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | U | The estimate. | Finite. |
- **Result:** A `T` (unit U): `Xtol + Rtol * |x|`, the allowed width.
- **Errors:** none. It does not fail.
- **Method:** One sum and one product.
- **Example:**

```go
o := roots.DefaultOptions[float64]()
fmt.Println(o.Tolerance(1))
```

```text
2.0008881784197e-12
```

### `Options.Converged`

- **In plain words:** Tells you if an interval is narrow enough. Use it when you want to test a bracket by yourself.

- **Call:** `func (o Options[T]) Converged(a, b, x T) bool`
  Single precision: the method works on `Options[float32]` in the same way.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a`, `b` | `T` | U | The ends of the interval. | Finite. Any order. |
  | `x` | `T` | U | The estimate. | Finite. |
- **Result:** A `bool`: `true` when the width of the interval is at most `Tolerance(x)`.
- **Errors:** none. It does not fail.
- **Method:** It compares the width with `Options::tolerance`.
- **Example:**

```go
o := roots.DefaultOptions[float64]()
fmt.Println(o.Converged(1.4, 1.5, 1.45))
```

```text
false
```

### `Options.Validate`

- **In plain words:** Checks that your settings make sense. Use it after you change a field.

- **Call:** `func (o Options[T]) Validate() error`
  Single precision: the method works on `Options[float32]` in the same way.
- **Inputs:** 

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | the settings | `Options[T]` | none | The value that has the method. | `Xtol` and `Rtol` finite and at least 0; `MaxIter` at least 1. |
- **Result:** `nil` when the settings are valid.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: `Xtol` or `Rtol` is negative, NaN or infinite, or `MaxIter` is 0. The error names the first wrong field, in that order. Correct it: Correct the field that `Reason` names.
- **Method:** It tests each field.
- **Example:**

```go
o := roots.DefaultOptions[float64]()
o.Xtol = -1
err := o.Validate()
fmt.Println(err)
fmt.Println(errors.Is(err, roots.ErrInvalidInput))
```

```text
invalid input: xtol must be finite and at least 0
true
```

### `SolveSystem`

- **In plain words:** Finds the point where n equations are all zero at the same time. Use it when you have a few unknowns and no formula for the slopes.

- **Call:** `func SolveSystem[T Float](f func(x, out []T) bool, x []T, o SystemOptions[T]) (SystemRoot[T], error)`
  Single precision: use `float32` values. Then the result is a `SystemRoot[float32]`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(x, out []T) bool` | unknowns in, equations out | Your function. It fills `out` with the n residuals. It returns `false` for a point that is not allowed. | The residuals at the start point are finite. |
  | `x` | `[]T` | unknowns | The start point. It is not changed. | 1 to 50 finite values. |
  | `o` | `SystemOptions[T]` | `FTol`: equations; `XTol`: unknowns | The settings. Get them from `DefaultSystemOptions`. | `FTol` and `XTol` are finite and at least 0. `MaxEvals` is at least 1. `Scale` and `Step` are nil or n finite values above 0. |
- **Result:** A `SystemRoot[T]` (and an `error`). Fields: `X` and `F` (`[]T`: the root and the residuals there), `Stop` (`SystemResidual`, `SystemStep`, `SystemNoProgress` or `SystemEvaluationLimit`), `Residual` (largest absolute residual), `Iterations`, `Evaluations`, `JacobianEvaluations` (`uint32`) and `Condition` (condition estimate of the Jacobian). `SystemNoProgress` means the point may be a local minimum and no root.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: n is not from 1 to 50, the start point or an option is not valid, or a callback refuses the start point or a difference step. Correct it: Correct the argument that `Reason` names.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at the start point or in a difference step. Correct it: Make `f` return finite numbers.
- **Method:** Powell's dogleg method with Broyden updates and a forward difference Jacobian.
- **Example:**

```go
// x^2 + y^2 = 4 and x y = 1, from (2, 0.5).
f := func(x, out []float64) bool {
	out[0] = x[0]*x[0] + x[1]*x[1] - 4
	out[1] = x[0]*x[1] - 1
	return true
}
x := []float64{2, 0.5}
r, err := roots.SolveSystem(f, x, roots.DefaultSystemOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("x %.8f y %.8f\n", r.X[0], r.X[1])
fmt.Printf("stop %v\n", r.Stop)
```

```text
x 1.93185165 y 0.51763809
stop Residual
```

### `SolveSystemWithJacobian`

- **In plain words:** The same as `SolveSystem`, and you give the Jacobian. Use it when the Jacobian is easy to write: it needs fewer calls of `f`.

- **Call:** `func SolveSystemWithJacobian[T Float](f, jac func(x, out []T) bool, x []T, o SystemOptions[T]) (SystemRoot[T], error)`
  Single precision: use `float32` values. Then the result is a `SystemRoot[float32]`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | `func(x, out []T) bool` | unknowns in, equations out | Your function. It fills `out` with the n residuals. It returns `false` for a point that is not allowed. | The residuals at the start point are finite. |
  | `jac` | `func(x, out []T) bool` | equations per unknown | Your Jacobian. It fills the row-major n by n matrix: `out[i*n+j]` is the derivative of equation i by unknown j. It returns `false` for a point that is not allowed. | Finite entries. `o.Step` is not used. |
  | `x` | `[]T` | unknowns | The start point. It is not changed. | 1 to 50 finite values. |
  | `o` | `SystemOptions[T]` | `FTol`: equations; `XTol`: unknowns | The settings. Get them from `DefaultSystemOptions`. | `FTol` and `XTol` are finite and at least 0. `MaxEvals` is at least 1. `Scale` and `Step` are nil or n finite values above 0. |
- **Result:** A `SystemRoot[T]` (and an `error`). Fields: `X` and `F` (`[]T`: the root and the residuals there), `Stop` (`SystemResidual`, `SystemStep`, `SystemNoProgress` or `SystemEvaluationLimit`), `Residual` (largest absolute residual), `Iterations`, `Evaluations`, `JacobianEvaluations` (`uint32`) and `Condition` (condition estimate of the Jacobian). `SystemNoProgress` means the point may be a local minimum and no root.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`). Cause: n is not from 1 to 50, the start point or an option is not valid, or a callback refuses the start point or a difference step. Correct it: Correct the argument that `Reason` names.
  - `ErrNonFiniteValue` (`*NonFiniteValueError[T]`). Cause: `f` returned NaN or infinity at the start point or in a difference step. Correct it: Make `f` return finite numbers.
- **Method:** The method of `SolveSystem` with your Jacobian.
- **Example:**

```go
// x^2 + y^2 = 4 and x y = 1, from (2, 0.5).
f := func(x, out []float64) bool {
	out[0] = x[0]*x[0] + x[1]*x[1] - 4
	out[1] = x[0]*x[1] - 1
	return true
}
jac := func(x, out []float64) bool {
	out[0], out[1], out[2], out[3] = 2*x[0], 2*x[1], x[1], x[0]
	return true
}
x := []float64{2, 0.5}
r, err := roots.SolveSystemWithJacobian(f, jac, x, roots.DefaultSystemOptions[float64]())
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("x %.8f y %.8f\n", r.X[0], r.X[1])
fmt.Printf("stop %v\n", r.Stop)
```

```text
x 1.93185165 y 0.51763809
stop Residual
```

### Real roots of an integer polynomial

These 14 functions count and find the real roots of a polynomial with integer coefficients exactly. They are a native port of the Rust module `sturm`. The coefficients are `[]int64`, constant term first, degree at most 30 (`MaxDegree`). The plain call comes first.

```go
n, err := roots.CountRealRoots([]int64{1, -3, 0, 1}) // x^3 - 3x + 1
fmt.Println(n, err)
```

```text
3 <nil>
```

- `CountRealRoots(c)`, `CountRealRootsRational(num, den)`, `CountRealRootsIn(c, aNum, aDen, bNum, bDen)` and `CountRealRootsInRational(...)` give the number of distinct real roots, in all of R or in `(a, b]`.
- `CountPositiveRoots(c)` and `CountNegativeRoots(c)` count the roots above and below 0.
- `HasMultipleRoot(c)` tells if a root is repeated. `SquareFreePart(c)` gives the primitive integer coefficients as `[]*big.Int` and the degree. `SturmSequence(c)` gives the members as `[][]*big.Int`.
- `SignChanges(c)` counts the sign changes of the coefficients. `RootBound(c)` gives `B` with `|x| < B` for each root.
- `IsolateRealRoots(c)` gives `[]Interval` (`Lo`, `Hi`), one for each root, in the unit of `x`, rising. `RefineRealRoots(c, intervals, tolerance)` and `RealRoots(c)` give `[]RefinedRoot` (`Root`, `Width`).
- Errors: `*InvalidInputError` for an empty or zero polynomial, degree above 30, `a >= b`, a zero denominator, a negative tolerance or an interval with no sign change. `*OverflowError` (sentinel `ErrOverflow`) when a 128-bit step overflows: no wrong number is given.

## Errors

Every error from a solver is a pointer to one of four types. Each type has a sentinel value.

| Sentinel | Type | Fields |
|---|---|---|
| `ErrNoSignChange` | `*NoSignChangeError[T]` | `Lo`, `Hi`, `FLo`, `FHi` |
| `ErrNonFiniteValue` | `*NonFiniteValueError[T]` | `X`, `Value` |
| `ErrInvalidInput` | `*InvalidInputError` | `Reason` (text) |
| `ErrIterationLimit` | `*IterationLimitError[T]` | `Best`, `Bracket`, `Iterations`, `Evaluations` |

- Test the kind with `errors.Is(err, roots.ErrNoSignChange)`.
- Read the data with `errors.As`: declare `var e *roots.NoSignChangeError[float64]`, then call `errors.As(err, &e)`.
- `err.Error()` gives a text, for example `no sign change in the bracket [3, 4]: f(lo) = 7, f(hi) = 14`.
- A search that stops with `ErrIterationLimit` is not a result. `Best` is only the best estimate so far.

## Number types

- `Float` is the type set `~float32 | ~float64`. Each function is generic over it.
- All numbers in one call have the same type `T`. Go infers `T` from the arguments. Write `roots.Brent[float32](...)` to choose it.
- With `float32`, the function, the options and the result use single precision. Single precision has about 7 decimal digits. Double precision (`float64`) has about 15.
- `DefaultOptions[float32]()` has `Rtol` = 4 times the single-precision epsilon.
- Counts are `uint32`: `MaxIter`, `Iterations`, `Evaluations` and `maxSteps`.
- `Stop` is an integer type with the names `StopExactZero`, `StopTolerance` and `StopNoProgress`. `NoProgress` means that the two ends of the interval are neighbouring floating-point numbers.

## Accuracy

The tests compare the Go results with the Rust results of the library in every bit. They check all solvers, in `float64` and in `float32`. The difference is 0 bits.
The Rust results themselves were compared with a slow reference method and with two other well-known solvers. The report checks 204 test problems in `float64` and 193 in `float32`. The largest error is 0.9992 times the allowed tolerance in `float64` and 1.0000 times in `float32`. A value of 1 or less means that every error is inside the tolerance.
The function that you write is your own. For example, the `math.Exp` function of Go can differ in the last bit from the Rust one.
This is test coverage. It is not a promise for all inputs.

## Release notes

Newest first. Only changes that a Go user can see are here. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md) has all languages.

### Go 0.1.1

- First Go release, for the module `ricemath.com/roots`.
- Solvers: `Bisect`, `Brent`, `TOMS748`, `Chandrupatla`, `ITP`, `Ridders`, `Newton` and `Halley`.
- `ExpandBracket`, `DefaultOptions`, and the error types.
- Real roots of an integer polynomial: `CountRealRoots`, `IsolateRealRoots`, `RealRoots` and the 11 other functions of the Rust module `sturm`.
- Version v0 makes no stability promise.

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-roots/issues).

## Technical notes

These notes are for people who work on the module.

- The module is a port of the Rust crate of this repository. The solvers take the same steps, so the results agree in the bits.
- The tests replay the generated test data of the repository for `float64` and `float32`.
- The Go standard library is the only dependency. There is no `require` and no `go.sum`.
- A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate.
- More: [pkg.go.dev](https://pkg.go.dev/ricemath.com/roots) and [docs/go.md](https://github.com/ricemath/ricemath-roots/blob/main/docs/go.md).
- The test `TestReadmeExamplesRun` in `go/docs_test.go` runs each example of this page and compares the output.
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-roots/blob/main/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-roots/blob/main/go/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
