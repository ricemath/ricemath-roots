# Root-finding how-to guides

Find a zero (root) of a continuous real function with a bracketed root-finding method in Rust. Root estimates and interval ends have the units of your input; function values have the units of your output.

## What you can compute

- [Find a root without derivatives](find-root-without-derivatives.md): use Brent's method or choose TOMS 748, Chandrupatla, ITP or Ridders with the same call shape.
- [Find a root with bisection](find-root-with-bisection.md): halve a bracket with a sign change, including an example with single precision (`f32`).
- [Find a root with derivatives](find-root-with-derivatives.md): supply a first derivative for safeguarded Newton or first and second derivatives for safeguarded Halley.
- [Expand an interval to bracket a root](expand-interval-to-bracket-root.md): search for a sign change, then pass the interval to a solver.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): this library has no call that takes an uncertainty.

Each page gives a runnable Rust example, input units and ranges, errors, stopping rules and validation coverage. All task groups in the [README](../../README.md#what-you-can-compute) have a guide above.

## Which function do I need?

Start with what you know about the function and interval. Every solver needs a continuous function and a bracket with opposite endpoint signs or an endpoint zero. A sign change across a pole does not establish a root.

| Question or search term | Function | Guide |
|---|---|---|
| I have a bracket but no derivative; Brent's method or `brentq` | `brent` | [Find a root without derivatives](find-root-without-derivatives.md) |
| I want interval halving, binary search for a zero, or bisection | `bisect` | [Find a root with bisection](find-root-with-bisection.md) |
| I need TOMS Algorithm 748, Alefeld–Potra–Shi (1995) | `toms748` | [Find a root without derivatives](find-root-without-derivatives.md) |
| I need Chandrupatla's hybrid quadratic/bisection method (1997) | `chandrupatla` | [Find a root without derivatives](find-root-without-derivatives.md) |
| I need ITP, interpolate–truncate–project, Oliveira–Takahashi (2020) | `itp` | [Find a root without derivatives](find-root-without-derivatives.md) |
| I need Ridders' exponential interpolation method (1979) | `ridders` | [Find a root without derivatives](find-root-without-derivatives.md) |
| I know the first derivative; Newton or Newton–Raphson with a bracket safeguard | `newton` | [Find a root with derivatives](find-root-with-derivatives.md) |
| I know first and second derivatives; Halley's method with a bracket safeguard | `halley` | [Find a root with derivatives](find-root-with-derivatives.md) |
| My interval has no sign change; bracket search or interval expansion | `expand_bracket` | [Expand an interval to bracket a root](expand-interval-to-bracket-root.md) |

The derivative-free functions share the `f, a, b, options` call shape. Newton and Halley also take an initial estimate inside the bracket. Expansion returns a bracket rather than a root estimate.

## Check inputs, errors and precision

The [README input and error reference](../../README.md#check-inputs-handle-errors-and-choose-precision) explains `Options`, `Error`, `Root`, stopping reasons, `f32`, `f64` and `no_std`. Use the [local dependency setup](../../README.md#install-and-find-a-root-with-brents-method) before running examples.

The [validation report](../validation-report.json) records fixture coverage, errors and evaluation counts. These results do not guarantee accuracy for an arbitrary function. The [README citation table](../../README.md#trace-methods-and-citations) links the method specs and records which sources were read.

## Use another language

See the [README binding links](../../README.md#use-c-go-javascript-or-python-bindings) for C, Go, JavaScript/WebAssembly and Python interfaces.
