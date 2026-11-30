# C library

The C library in `capi/` is a thin layer over the Rust `ricemath-roots` crate.
It has no algorithm of its own. It exposes all solvers and bracket expansion for
`double` (f64) and `float` (f32) through [the C99 header](../capi/include/ricemath_roots.h).
It is not published.

## Build and link on Linux

Run from the repository root:

```sh
cargo build --release -p ricemath-roots-capi
```

This builds `target/release/libricemath_roots_capi.a` and
`target/release/libricemath_roots_capi.so`. Include `ricemath_roots.h` in your
program. To compile and link `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o prog
./prog
```

To use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_roots_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The C library currently requires Rust's standard library. A `no_std` build of the
C library for microcontrollers is not made yet; the Rust core supports `no_std`.

## Functions and callbacks

The name `rm_roots_<solver>` selects f64; the ending `_f32` selects f32.
The solvers are `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`,
`newton` and `halley`. `rm_roots_expand_bracket` expands an interval about its
centre by a `factor` greater than one, up to `max_steps` times. It returns a
bracket to pass to a solver, rather than a root.

The callback forms for f64 are:

```c
double f(double x, void *ctx);
void f_d1(double x, void *ctx, double *value, double *d1);
void f_d2(double x, void *ctx, double *value, double *d1, double *d2);
```

The f32 forms replace every `double` with `float`. The library passes `ctx`
unchanged to every callback. It may point to caller-owned parameters or counters,
or be null if the callback accepts that. Keep the pointed-to data valid throughout
the call. Newton uses the value/first-derivative form; Halley also needs the second
derivative. Each derivative callback writes all its outputs, and must not retain
the output pointers. A callback invocation counts as one evaluation, including
when it supplies derivatives. A missing or nonfinite value returns status 2;
nonfinite derivatives cause a safeguarded bisection step.

Bracketing solvers take `f, ctx, a, b, options, out`. Newton and Halley also take
`x0` between `b` and `options`; choose it inside the bracket. Endpoints may be in
either order. A solver needs a sign change or an endpoint zero; continuity and
the absence of poles inside the bracket are the caller's responsibility.

## Options and outputs

Call `rm_roots_options_default(&options)` before changing fields of an
`rm_roots_options`. For f32, use `rm_roots_options_default_f32` and
`rm_roots_options_f32`. Both functions return a status. The fields are:

| Field | Meaning | Default |
|---|---|---|
| `xtol` | Finite, nonnegative absolute tolerance | `2e-12`, rounded to the type |
| `rtol` | Finite, nonnegative relative tolerance | `4 * EPSILON` of the type |
| `max_iter` | Positive iteration limit (`uint32_t`) | `100` |

The tolerance stop tests bracket width against `xtol + rtol * abs(root)`.

`rm_roots_result` contains `root`, its function `value`, bracket ends `lo` and
`hi`, `iterations`, `evaluations`, and `stop`. Counts have type `uint32_t` and
`stop` has type `int32_t`. `rm_roots_result_f32` uses floats for the four numeric
values. `rm_roots_bracket` contains `lo`, `hi`, `f_lo`, `f_hi` and `evaluations`;
`rm_roots_bracket_f32` is its float counterpart.

Every solver returns an `int32_t` status. Status 0 writes the output. Solver
status 4 writes the best estimate in `root`, the current bracket and counts,
with `value` set to NaN and `stop` set to 0. Every other status leaves the output
unchanged. Bracket expansion writes its output only on status 0. Inspect the
status before reading an output; do not treat a partial result as a successful stop.

| Status | Constant | Meaning |
|---|---|---|
| 0 | `RM_ROOTS_OK` | Successful result |
| 1 | `RM_ROOTS_NO_SIGN_CHANGE` | Bracket has no sign change |
| 2 | `RM_ROOTS_NON_FINITE_VALUE` | Callback value is NaN or infinity |
| 3 | `RM_ROOTS_INVALID_INPUT` | Invalid input or options |
| 4 | `RM_ROOTS_ITERATION_LIMIT` | Iteration limit; best estimate written |
| 5 | `RM_ROOTS_NULL_POINTER` | Required pointer or callback is null |
| 6 | `RM_ROOTS_PANIC` | Caught Rust panic |
| 7 | `RM_ROOTS_UNKNOWN_ERROR` | Unrecognized core error |

| Stop | Constant | Meaning |
|---|---|---|
| 0 | `RM_ROOTS_STOP_NONE` | No successful stop reason (partial result) |
| 1 | `RM_ROOTS_STOP_EXACT_ZERO` | Computed function value is exactly zero |
| 2 | `RM_ROOTS_STOP_TOLERANCE` | Bracket meets tolerance |
| 3 | `RM_ROOTS_STOP_NO_PROGRESS` | Bracket endpoints are neighbouring floats |

`rm_roots_status_name(status)` returns a static, nul-terminated name, or
`"unknown"` for an unrecognized code. `rm_roots_version()` returns a static,
nul-terminated core version string. Do not free either string.

## Error details

Each of `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`,
`newton`, `halley` and `expand_bracket` has `rm_roots_<solver>_detail` and
`rm_roots_<solver>_detail_f32` variants (18 functions). They take the same
arguments plus a final `rm_roots_error *detail` or `rm_roots_error_f32 *detail`.
The existing functions keep their status and output behavior.

```c
typedef struct rm_roots_error {
    int32_t status; double x; double value; double lo; double hi;
    double f_lo; double f_hi; char reason[64];
} rm_roots_error;
```

`rm_roots_error_f32` replaces all six `double` fields with `float`.
A null `detail` is accepted. A non-null `detail` must be aligned and writable
without races throughout the call. The library writes it once before returning,
for every status including 5. All six floats start as NaN and all 64 bytes of
`reason` start as zero; the following fields are then written:

| Status | Fields written |
|---|---|
| 0 | `status` only |
| 1 | `status`, `lo`, `hi`, `f_lo`, `f_hi` from the core error |
| 2 | `status`, `x`, `value` from the core error |
| 3 | `status`, `reason` |
| 4 | `status`, `x = best`, `lo`, `hi` from the core error bracket |
| 5, 6, 7 | `status` only |

`reason` is the text of the Rust core, cut at 63 bytes and ended by a 0 byte.

## Pointer, panic and thread rules

A null callback, options pointer or output pointer returns status 5 where that
argument exists. `ctx` may be null. Non-null pointers must be aligned and valid
for their types; options must be initialized and readable, and output storage
must be writable. Callbacks must not invalidate caller arguments.

The wrapper catches unwinding Rust solver panics and returns status 6 without
writing the output. An aborting panic cannot be caught. A callback must not
unwind or `longjmp` out of the library; the panic handler does not make such
control transfers safe.

There is no global state. Calls on separate data may run concurrently. A
callback and its context must be safe for the threads that call it. The caller
must prevent data races on options, output storage and callback data.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It solves `x*x*x - 2*x - 5` on `[2, 3]` with Brent (f64) and ITP (f32), then
`cos(x) - x` on `[0, 1]` with Newton, derivative `-sin(x) - 1` and `x0 = 0.5`.
The last two calls show the error details: no sign change for `x*x + 1` on
`[-1, 1]`, and invalid options with `max_iter = 0`.
Compile it by replacing `prog.c` in either command above with
`capi/examples/example.c`.

The gate compiles and runs this program against both libraries and compares its
output with this block:

<!-- expected output of capi/examples/example.c -->
```text
brent: root=2.09455148154275 evaluations=19 stop=2
itp_f32: root=2.09455 evaluations=9 stop=2
newton: root=0.739085133215161 evaluations=21 stop=1
bisect: status=1 (no_sign_change) f(lo)=2 f(hi)=2
bisect: status=3 (invalid_input) reason=max_iter must be at least 1
```
