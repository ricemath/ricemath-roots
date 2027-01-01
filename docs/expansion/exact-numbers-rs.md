# Exact numbers in Rust

The owner rule of 2026-12-24 requires exact numbers to stay exact in the
arithmetic, with one rounding to the float type. An exact number has no
measurement in it: an integer, a fraction of integers in a formula, a number
defined by a standard, or a mathematical constant such as pi or ln 10.

The rule has seven parts:

- **a. Fractions:** write two integers and one division in the float type,
  such as `1.0 / 3.0`, rather than `0.3333333333333333`.
- **b. Exact factors:** combine exact factors before rounding. For example,
  `(2/3) * (9/4)` becomes the single fraction `3/2`.
- **c. Fewest roundings:** for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- **d. Powers:** use products or `powi` for integer exponents, `sqrt` for
  `1/2`, and `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one
  constant.
- **e. Mathematical constants:** use `core::f64::consts` or
  `core::f32::consts`, or one constant with 17 significant digits and its
  exact formula in a comment. A number defined by a standard has all its
  digits. Source access must still follow the repository provenance rules.
- **f. Powers of ten:** write `1eN` for nonnegative `N`. For negative powers,
  divide, as in `x / 1e7`.
- **g. Other numbers:** write a measured, fitted, or chosen number as its
  source prints it, with a `cited` mark.

## The check and its marks

Run `python3 -I tools/check_exact_numbers.py --self-test` to exercise the
in-memory cases, and `python3 -I tools/check_exact_numbers.py` to check the
scope. The gate runs these commands directly before printing `GATE GREEN`.
The checker uses only the Python standard library.

`tools/exact_scope.txt` lists paths relative to the repository root, sorted,
one per line. Empty lines are ignored. A missing file fails the check. The
checker reads production code up to a line `#[cfg(test)]`. It skips strings,
raw strings, character literals, and comments, including nested block
comments. Lifetimes remain code. Integers, integer suffixes, base-prefixed
integers, tuple indices, ranges, and integer method calls are not decimal
float literals.

A decimal float literal passes when its exact decimal value is an integer
or its reduced denominator is a power of two. Thus `0.125` passes and `0.1`
does not. Underscores and float suffixes do not affect the value. The check
uses rational arithmetic and never converts the token to a binary float.

An otherwise refused literal needs one of these marks. A mark starts the
text of a `//` comment, after optional whitespace:

- `// cited: <source>` exempts that line for a measured, fitted, or chosen
  number with a citation to its documentation.
- `// cited-begin: <source>` through `// cited-end` exempts such a block.
- `// exact-ok: <reason>` exempts a tolerance or algorithm limit on that
  line. It must never excuse a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` exempts only a
  table of mathematical constants under part e. The reason supplies the
  exact formula or generator.

Each colon requires nonempty text. A later mention such as
`// note: cited: x` is not a mark. Line marks do not extend to the next
line, and end marks close their corresponding block. The checker validates
mark syntax; review must check that the source and reason justify the use.
It does not algebraically enforce parts b through f.

A refusal exits with code 1 and reports
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
A successful scope check prints `check_exact_numbers: ok`. The self-test
prints `check_exact_numbers self-test: ok`.

## Initial scope and deferred files

Of the 21 tracked hand-written Rust files under `src/`, **17** pass and
are included in `tools/exact_scope.txt`. There are no generated files in
this set. Files in a folder named `generated`, or whose first comment says
a tool writes them, must stay outside the scope. A task adding a source
file with new functions adds its path to the scope.

These existing files stay outside the scope for a later task:

| File | Refused literals |
|---|---:|
| `src/itp.rs` | 1 |
| `src/options.rs` | 1 |
| `src/polynomial.rs` | 3 |
| `src/system.rs` | 3 |
| Total | 8 |

No existing library number or public name changes in this task. The check
applies to the scoped files, including future changes in them.
