# ricemath-roots, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-roots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-roots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-roots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-roots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-roots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-roots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-roots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-roots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-roots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-roots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-roots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-roots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-roots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-roots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-roots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-roots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-roots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-roots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-roots/blob/main/blood/README.md)

Many problems ask this question: for which input does a calculation give zero? This library answers it. The answer is called a root. For example, you know the balance of a loan after 12 months, and you want the interest rate that makes the balance zero. You write the calculation as a function. You give the library an interval where the answer must be. It returns the number that you want. Engineers, scientists and programmers use it. It works in Rust, and the pages of other languages show the same functions.

This page is for the C library. It has the solvers `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton` and `halley`, and bracket expansion. Each one works with `double` (64-bit) and with `float` (32-bit). The header `ricemath_roots.h` is C99. The same header also works in C++.

## Install

The library is in this repository. It is in no package registry. Build it from a checkout, on Linux, with a Rust toolchain (`cargo`) and a C compiler:

```sh
cargo build --release -p ricemath-roots-capi
```

This makes `target/release/libricemath_roots_capi.a` (static) and `target/release/libricemath_roots_capi.so` (shared). The library needs the Rust standard library. Version: 0.2.0 (not released as a package).

Include line:

```c
#include "ricemath_roots.h"
```

Compile and link `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o prog
./prog
```

Use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_roots_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Prebuilt archives

Open the [GitHub Releases page](https://github.com/ricemath/ricemath-roots/releases).
Select the required version.
Download its archive and `SHA256SUMS.txt`.
The archive name is `ricemath-roots-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-roots-capi-<version>-<target>.zip`.

| Target | System | Format |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64 | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux, Arm64 | `.tar.gz` |
| `x86_64-apple-darwin` | macOS, x86-64 | `.tar.gz` |
| `aarch64-apple-darwin` | macOS, Arm64 | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `.zip` |
| `aarch64-pc-windows-msvc` | Windows, Arm64, MSVC | `.zip` |

The Windows on Arm64 archive is `ricemath-roots-capi-<version>-aarch64-pc-windows-msvc.zip`.

The normal archive is recommended. It has no processor-level suffix and works
with the target system's baseline processor. Choose it when you are unsure.

Linux and Windows x86-64 also have fixed-level archives. Their names end in
`-x86-64-v3.tar.gz` or `-x86-64-v4.tar.gz` on Linux, and `-x86-64-v3.zip` or
`-x86-64-v4.zip` on Windows. For example,
`ricemath-roots-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz` is the
Linux v3 archive. Each has the same functions, inputs, units, errors and result
bits as the normal archive. They do not select a lower processor level at run time.

| Archive level | Processor and operating system requirements |
|---|---|
| Normal (no suffix) | The baseline processor for the target in the table above. |
| `x86-64-v3` | All x86-64-v2 features plus AVX, AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE and OS support for AVX state. |
| `x86-64-v4` | All v3 features plus AVX-512F, AVX-512BW, AVX-512CD, AVX-512DQ and AVX-512VL, with OS support for AVX-512 state. |

The v2 features are CMPXCHG16B, LAHF/SAHF, POPCNT, SSE3, SSSE3, SSE4.1 and SSE4.2.
On Linux, run `lscpu` to see the processor flags. Compare the full feature list;
AVX2 alone does not prove v3 support, and AVX-512F alone does not prove v4 support.
On Windows, use Microsoft Sysinternals Coreinfo and check processor features and
OS support. In a virtual machine, check the features exposed to that machine.
A program that loads an archive on a processor below its level can stop with an
illegal instruction. This is a process failure, not a solver error code.

The release notes state the replay result for each archive. A v4 archive marked
"built and not run" was compiled on a runner without the full processor level;
its results were not checked there. Prefer the normal archive if you need a
replay-checked download. The quick-start example below works with every level
on a supported processor and gives the same result.

Put the downloaded files in one directory.
Run this command before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
```

The `--ignore-missing` option permits a download for only one target.
If you download all ten archives, use `sha256sum -c SHA256SUMS.txt`.
Each downloaded archive must report `OK`.
Use a SHA-256 tool on Windows if `sha256sum` is not installed.

Extract the verified archive.
Its directory contains `include/ricemath_roots.h`, `lib/`, and the license notices.
The `lib/` directory contains the shared and static libraries.
Windows includes the DLL import library, with the `.dll.lib` suffix.
Tags `v<version>` and `c-v<version>` start release builds.
A manual workflow run supplies test archives as workflow artifacts.
A manual run does not upload files to a GitHub Release.

### pkg-config and CMake

Each archive has `lib/pkgconfig/ricemath_roots.pc` and
`lib/cmake/ricemath_roots/ricemath_rootsConfig.cmake`.
Both files find the archive from their own place, so you can move the extracted folder.

The shared library is named `libricemath_roots_capi.so` on Linux and `@rpath/libricemath_roots_capi.dylib` on macOS.
A program finds it at run time through the rpath or a standard folder, not through the build folder.
To give the rpath, link with `-Wl,-rpath,/path/to/archive/lib` (Linux and macOS), or set the rpath in your build tool.
The Linux archive needs glibc 2.34 or newer: `objdump -T` shows `GLIBC_2.34` as the highest `GLIBC_` symbol version of the Linux shared library.

pkg-config (use `--static` for the static library):

```sh
cc -std=c99 main.c $(PKG_CONFIG_PATH=/path/to/archive/lib/pkgconfig pkg-config --cflags --libs ricemath_roots) -o main
```

CMake:

```cmake
find_package(ricemath_roots REQUIRED PATHS /path/to/archive/lib/cmake/ricemath_roots)
add_executable(main main.c)
target_link_libraries(main ricemath::roots)          # shared library
# target_link_libraries(main ricemath::roots_static) # static library
```

## Quick start

A program that gets a result. It finds the root of `x*x*x - 2*x - 5` in `[2, 3]`.

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_brent(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_brent_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154275 evaluations=19 stop=2
f32: root=2.09455 evaluations=14 stop=2
```

A program that shows an error. A bracket with no sign change gives status 1. The `_detail` function also gives the numbers of the error.

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double positive(double x, void *ctx) {
    (void)ctx;
    return x * x + 1;
}

int main(void) {
    rm_roots_options o;
    rm_roots_result r;
    rm_roots_error detail;
    int32_t status;
    rm_roots_options_default(&o);
    status = rm_roots_bisect_detail(positive, NULL, -1, 1, &o, &r, &detail);
    printf("status=%d (%s) f(lo)=%g f(hi)=%g\n", (int)status, rm_roots_status_name(status), detail.f_lo, detail.f_hi);
    return 0;
}
```

Printed result:

```text
status=1 (no_sign_change) f(lo)=2 f(hi)=2
```

The longer program [capi/examples/example.c](https://github.com/ricemath/ricemath-roots/blob/main/capi/examples/example.c) shows more calls. It prints this:

<!-- expected output of capi/examples/example.c -->
```text
brent: root=2.09455148154275 evaluations=19 stop=2
itp_f32: root=2.09455 evaluations=9 stop=2
newton: root=0.739085133215161 evaluations=21 stop=1
bisect: status=1 (no_sign_change) f(lo)=2 f(hi)=2
bisect: status=3 (invalid_input) reason=max_iter must be at least 1
```

## Functions

The name `rm_roots_<name>` uses `double`. The name `rm_roots_<name>_f32` uses `float`. In the tables below, U is the unit of the input `x` and V is the unit of the output of your callback. The library does not check units.

- A **bracket** is an interval `[a, b]` where your function has a different sign at each end. A continuous function must be zero somewhere inside it.
- A **root** is an input for which your function gives zero.
- A **callback** is a C function that you write. The library calls it with `x` and your `ctx` pointer. One call counts as one evaluation. For a derivative callback, one call gives the value and the derivatives.
- **Tolerance** says how small the final bracket must be. The search stops when the bracket is not wider than `xtol + rtol * abs(root)`.

The callback types for `double` are:

```c
double f(double x, void *ctx);
void f_d1(double x, void *ctx, double *value, double *d1);
void f_d2(double x, void *ctx, double *value, double *d1, double *d2);
```

The `float` types use `float` in place of every `double`. The library passes `ctx` unchanged to every call. It can point to your parameters or counters, or it can be null. Keep the data valid until the solver returns. A callback must not unwind or `longjmp` out of the library. Choose `x0` inside the bracket.

| Function | Use |
|---|---|
| [`rm_roots_bisect`](#bisect-rm_roots_bisect) | Finds a root by cutting the interval in half again and again. |
| [`rm_roots_brent`](#brent-rm_roots_brent) | Finds a root in an interval quickly and safely. |
| [`rm_roots_toms748`](#toms748-rm_roots_toms748) | Finds a root in an interval with few calls of your function. |
| [`rm_roots_chandrupatla`](#chandrupatla-rm_roots_chandrupatla) | Finds a root in an interval with a good mix of speed and safety. |
| [`rm_roots_itp`](#itp-rm_roots_itp) | Finds a root in an interval and bounds the work that it needs. |
| [`rm_roots_ridders`](#ridders-rm_roots_ridders) | Finds a root in an interval with a smooth, steady search. |
| [`rm_roots_newton`](#newton-rm_roots_newton) | Finds a root when you can also give the slope of the function. |
| [`rm_roots_halley`](#halley-rm_roots_halley) | Finds a root when you can give the slope and the slope of the slope. |
| [`rm_roots_expand_bracket`](#expand_bracket-rm_roots_expand_bracket) | Looks for an interval with a sign change when you only know a place to start. |

Not in this language: attach_derivative

### bisect (`rm_roots_bisect`)

- **In plain words:** Finds a root by cutting the interval in half again and again. Use it when you want the simplest and most certain method. It is slow, but it always works on a valid bracket.

- **Call:**

```c
int32_t rm_roots_bisect(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_bisect_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_bisect(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_bisect_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154302 evaluations=41 stop=2
f32: root=2.09455 evaluations=22 stop=2
```

- **Method:** Bisection: it halves the interval and keeps the half with the sign change.

### brent (`rm_roots_brent`)

- **In plain words:** Finds a root in an interval quickly and safely. Use it as your first choice when you have a bracket and no derivative.

- **Call:**

```c
int32_t rm_roots_brent(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_brent_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_brent(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_brent_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154275 evaluations=19 stop=2
f32: root=2.09455 evaluations=14 stop=2
```

- **Method:** Brent's method: it uses interpolation and falls back to halving when the interpolation is poor.

### toms748 (`rm_roots_toms748`)

- **In plain words:** Finds a root in an interval with few calls of your function. Use it when each call is slow or costly.

- **Call:**

```c
int32_t rm_roots_toms748(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_toms748_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_toms748(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_toms748_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154233 evaluations=10 stop=2
f32: root=2.09455 evaluations=8 stop=2
```

- **Method:** TOMS 748: it uses higher-order interpolation inside the bracket and keeps the bracket valid.

### chandrupatla (`rm_roots_chandrupatla`)

- **In plain words:** Finds a root in an interval with a good mix of speed and safety. Use it when you want a method that is quick on smooth functions and still safe on hard ones.

- **Call:**

```c
int32_t rm_roots_chandrupatla(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_chandrupatla_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_chandrupatla(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_chandrupatla_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154263 evaluations=8 stop=2
f32: root=2.09455 evaluations=7 stop=2
```

- **Method:** Chandrupatla's method: it uses quadratic interpolation and falls back to halving.

### itp (`rm_roots_itp`)

- **In plain words:** Finds a root in an interval and bounds the work that it needs. Use it when you want a fast method with a firm limit on the number of steps.

- **Call:**

```c
int32_t rm_roots_itp(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_itp_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_itp(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_itp_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154233 evaluations=11 stop=2
f32: root=2.09455 evaluations=9 stop=2
```

- **Method:** ITP (interpolate, truncate, project): it interpolates, then moves the guess toward the middle of the interval.

### ridders (`rm_roots_ridders`)

- **In plain words:** Finds a root in an interval with a smooth, steady search. Use it when the function is smooth and you want a simple method that is faster than halving.

- **Call:**

```c
int32_t rm_roots_ridders(rm_roots_fn f, void *ctx, double a, double b,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_ridders_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double cubic(double x, void *ctx) {
    (void)ctx;
    return x * x * x - 2 * x - 5;
}
static float cubic_f32(float x, void *ctx) {
    (void)ctx;
    return x * x * x - 2.0f * x - 5.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_ridders(cubic, NULL, 2, 3, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_ridders_f32(cubic_f32, NULL, 2, 3, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=2.09455148154233 evaluations=47 stop=2
f32: root=2.09455 evaluations=12 stop=2
```

- **Method:** Ridders' method: it uses exponential interpolation and keeps a bracket as a safeguard.

### newton (`rm_roots_newton`)

- **In plain words:** Finds a root when you can also give the slope of the function. Use it when the slope is easy to write and you have a good first guess.

- **Call:**

```c
int32_t rm_roots_newton(rm_roots_fn_d1 f, void *ctx, double a, double b, double x0,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_newton_f32(rm_roots_fn_d1_f32 f, void *ctx, float a, float b, float x0,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn_d1` | U in; V and V per U out | Your callback: `void f(double x, void *ctx, double *value, double *d1)`. It writes the value and the slope. | Not null (status 5). The value must be finite. A zero or infinite slope is not an error. Write both outputs. Do not keep the pointers. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `x0` | `double` (`float` for `_f32`) | U | The first guess. | Finite and inside the closed bracket. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static void cosine(double x, void *ctx, double *value, double *d1) {
    (void)ctx;
    *value = cos(x) - x;
    *d1 = -sin(x) - 1;
}
static void cosine_f32(float x, void *ctx, float *value, float *d1) {
    (void)ctx;
    *value = cosf(x) - x;
    *d1 = -sinf(x) - 1.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_newton(cosine, NULL, 0, 1, 0.5, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_newton_f32(cosine_f32, NULL, 0, 1, 0.5f, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=0.739085133215161 evaluations=21 stop=1
f32: root=0.739085 evaluations=6 stop=1
```

- **Method:** Newton's method: it follows the tangent line, and it uses bisection when a step is refused.

### halley (`rm_roots_halley`)

- **In plain words:** Finds a root when you can give the slope and the slope of the slope. Use it when both are easy to write and you want fewer steps.

- **Call:**

```c
int32_t rm_roots_halley(rm_roots_fn_d2 f, void *ctx, double a, double b, double x0,
    const rm_roots_options *options, rm_roots_result *out);
int32_t rm_roots_halley_f32(rm_roots_fn_d2_f32 f, void *ctx, float a, float b, float x0,
    const rm_roots_options_f32 *options, rm_roots_result_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn_d2` | U in; V, V per U and V per U squared out | Your callback: `void f(double x, void *ctx, double *value, double *d1, double *d2)`. | Not null (status 5). The value must be finite. Write all three outputs. Do not keep the pointers. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The two ends of the bracket. | Finite. Any order. `f` must change sign between them, or be zero at an end. |
| `x0` | `double` (`float` for `_f32`) | U | The first guess. | Finite and inside the closed bracket. |
| `options` | `const rm_roots_options *` | `xtol`: U; `rtol`: none; `max_iter`: count | The settings. Fill it with `rm_roots_options_default` first. | Not null (status 5). `xtol` and `rtol` are finite and at least 0. `max_iter` is at least 1. The library only reads it. |
| `out` | `rm_roots_result *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status (`int32_t`, see Errors). On status 0 the library fills `rm_roots_result`: `root` (`double`, unit U: the root); `value` (`double`, unit V: `f(root)`); `lo` and `hi` (`double`, unit U: the final bracket); `iterations` and `evaluations` (`uint32_t`: the rounds, and the calls of your callback); `stop` (`int32_t`: 1 `RM_ROOTS_STOP_EXACT_ZERO`, 2 `RM_ROOTS_STOP_TOLERANCE`, 3 `RM_ROOTS_STOP_NO_PROGRESS`). On status 4 the library writes the best estimate in `root`, the bracket and the counts, with `value` NaN and `stop` 0. On any other status `out` stays as it was. For `_f32`, use `rm_roots_result_f32`: the four numbers are `float`.
- **Errors:** the function gives a status. It never aborts.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: `f(a)` and `f(b)` have the same sign. Give a bracket with a sign change, or call `rm_roots_expand_bracket` first.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: an end or an option is not valid. Give finite ends and valid options.
  - Status 4 `RM_ROOTS_ITERATION_LIMIT`: the search used `max_iter` iterations. Raise `max_iter` or the tolerance. The best estimate is in `out`.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f`, `options` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
  - To get the numbers of the error, call `rm_roots_<name>_detail` (see Errors).
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static void square(double x, void *ctx, double *value, double *d1, double *d2) {
    (void)ctx;
    *value = x * x - 2;
    *d1 = 2 * x;
    *d2 = 2;
}
static void square_f32(float x, void *ctx, float *value, float *d1, float *d2) {
    (void)ctx;
    *value = x * x - 2.0f;
    *d1 = 2.0f * x;
    *d2 = 2.0f;
}

int main(void) {
    rm_roots_options o;
    rm_roots_options_f32 o32;
    rm_roots_result r;
    rm_roots_result_f32 r32;
    rm_roots_options_default(&o);
    rm_roots_options_default_f32(&o32);
    if (rm_roots_halley(square, NULL, 0, 2, 1, &o, &r) == RM_ROOTS_OK) {
        printf("f64: root=%.15g evaluations=%u stop=%d\n", r.root, (unsigned)r.evaluations, (int)r.stop);
    }
    if (rm_roots_halley_f32(square_f32, NULL, 0, 2, 1, &o32, &r32) == RM_ROOTS_OK) {
        printf("f32: root=%.6g evaluations=%u stop=%d\n", r32.root, (unsigned)r32.evaluations, (int)r32.stop);
    }
    return 0;
}
```

Printed result:

```text
f64: root=1.41421356237309 evaluations=10 stop=2
f32: root=1.41421 evaluations=20 stop=2
```

- **Method:** Halley's method: it uses the first and second derivatives for each step, and it uses bisection when a step is refused.

### expand_bracket (`rm_roots_expand_bracket`)

- **In plain words:** Looks for an interval with a sign change when you only know a place to start. It makes the interval wider again and again, around the same centre. Use it before `brent` or `bisect`.

- **Call:**

```c
int32_t rm_roots_expand_bracket(rm_roots_fn f, void *ctx, double a, double b,
    double factor, uint32_t max_steps, rm_roots_bracket *out);
int32_t rm_roots_expand_bracket_f32(rm_roots_fn_f32 f, void *ctx, float a, float b,
    float factor, uint32_t max_steps, rm_roots_bracket_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `rm_roots_fn` | U in, V out | Your callback: `double f(double x, void *ctx)`. | Not null (status 5). Must return a finite number. |
| `ctx` | `void *` | none | A pointer that the library passes to `f` unchanged. | May be null. You own the data. Keep it valid until the call returns. |
| `a`, `b` | `double` (`float` for `_f32`) | U | The start interval. | Finite. Any order. |
| `factor` | `double` (`float` for `_f32`) | none | How much the width grows at each step. 2 doubles it. | Finite and greater than 1. |
| `max_steps` | `uint32_t` | count | The largest number of widening steps. | 0 to 4294967295. With 0, only the start interval is checked. |
| `out` | `rm_roots_bracket *` | see Result | Where the library writes the result. | Not null (status 5). Aligned and writable. You own it. |

- **Result:** The return value is a status. On status 0 the library fills `rm_roots_bracket`: `lo` and `hi` (`double`, unit U: the new ends); `f_lo` and `f_hi` (`double`, unit V: the values there); `evaluations` (`uint32_t`: the calls of your callback). Give `lo` and `hi` to a solver. On any other status `out` stays as it was. For `_f32`, use `rm_roots_bracket_f32`.
- **Errors:** the function gives a status. It never aborts.
  - Status 3 `RM_ROOTS_INVALID_INPUT`: `factor` is not finite or not greater than 1, or an end is not finite (also after a widening that overflows). Correct the input.
  - Status 2 `RM_ROOTS_NON_FINITE_VALUE`: your callback gave NaN or infinity. Correct the callback.
  - Status 1 `RM_ROOTS_NO_SIGN_CHANGE`: no zero and no sign change appeared within `max_steps`. Raise `max_steps` or `factor`, or move the start interval.
  - Status 5 `RM_ROOTS_NULL_POINTER`: `f` or `out` is null. Give a valid pointer.
  - Status 6 `RM_ROOTS_PANIC`: the library caught an internal panic. Report it as a fault.
- **Example:**

```c
#include "ricemath_roots.h"
#include <math.h>
#include <stdio.h>

static double line(double x, void *ctx) {
    (void)ctx;
    return x - 10;
}
static float line_f32(float x, void *ctx) {
    (void)ctx;
    return x - 10.0f;
}

int main(void) {
    rm_roots_bracket b;
    rm_roots_bracket_f32 c;
    if (rm_roots_expand_bracket(line, NULL, 0, 1, 2, 10, &b) == RM_ROOTS_OK) {
        printf("f64: lo=%g hi=%g f_lo=%g f_hi=%g evaluations=%u\n", b.lo, b.hi, b.f_lo, b.f_hi, (unsigned)b.evaluations);
    }
    if (rm_roots_expand_bracket_f32(line_f32, NULL, 0, 1, 2, 10, &c) == RM_ROOTS_OK) {
        printf("f32: lo=%g hi=%g f_lo=%g f_hi=%g evaluations=%u\n", c.lo, c.hi, c.f_lo, c.f_hi, (unsigned)c.evaluations);
    }
    return 0;
}
```

Printed result:

```text
f64: lo=-15.5 hi=16.5 f_lo=-25.5 f_hi=6.5 evaluations=12
f32: lo=-15.5 hi=16.5 f_lo=-25.5 f_hi=6.5 evaluations=12
```

- **Method:** Widening about a fixed centre: each step multiplies the width by `factor`, and it needs two calls of `f`.

### solve_system (`rm_roots_solve_system`)

- **What it does:** Finds `x` with `F(x) = 0` for `n` equations in `n` unknowns (`n` from 1 to 50). The library finds the slopes by small steps. `rm_roots_solve_system_f32` uses `float`.
- **Plain call:** `rm_roots_solve_system(f, ctx, n, x, fx, &options, work, work_len, &result, &detail)`.
- **Inputs:** `f` reads `n` values at `x` (unit U of each unknown), writes `n` residuals (unit V of each equation), and returns 1. It returns 0 to refuse a point. `x` holds the start point and gets the root. `fx` gets the `n` residuals and can be null. `work` has `rm_roots_system_work_len(n)` numbers. `options.scale` and `options.step` are null or hold `n` values above 0. Write the defaults with `rm_roots_system_options_default` and change the fields.
- **Result:** Status 0 writes `result`: `residual` (largest absolute residual), `condition`, `iterations`, `evaluations`, `jacobian_evaluations`, and `stop` (1 residual, 2 step, 3 no progress, 4 call limit).
- **Errors:** Status 2: a residual is NaN or infinite. Status 3: `n` is not from 1 to 50, `work_len` is short, an option is not valid, or `f` refused the point. Status 5: a pointer or `f` is null. The error from your callback must not leave the callback: catch it and return 0.
- **With slopes:** `rm_roots_solve_system_with_jacobian(f, jac, ctx, ...)` and `rm_roots_solve_system_with_jacobian_f32` take `jac`, which writes the `n * n` slopes by row (`out[i * n + j]` is the slope of equation `i` with respect to unknown `j`).
- **Example:**

```c
#include "ricemath_roots.h"
#include <stdio.h>

static int circle(const double *x, double *out, void *ctx) {
    (void)ctx;
    out[0] = x[0] * x[0] + x[1] * x[1] - 4.0;
    out[1] = x[0] * x[1] - 1.0;
    return 1;
}

int main(void) {
    rm_roots_system_options o;
    rm_roots_system_result r;
    rm_roots_error e;
    double x[2] = {2.0, 0.5};
    double work[30];
    rm_roots_system_options_default(&o);
    if (rm_roots_solve_system(circle, NULL, 2, x, NULL, &o, work, 30, &r, &e) == RM_ROOTS_OK) {
        printf("x=%.6f y=%.6f stop=%d\n", x[0], x[1], (int)r.stop);
    }
    return 0;
}
```

Printed result:

```text
x=1.931852 y=0.517638 stop=1
```

### Helper functions

- `uint32_t rm_roots_system_work_len(uint32_t n);` returns `2 n^2 + 11 n`, or 0 when `n` is not from 1 to 50.

- `int32_t rm_roots_options_default(rm_roots_options *out);` writes the default settings. `rm_roots_options_default_f32` does the same for `rm_roots_options_f32`. `out` must not be null (status 5).
- `const char *rm_roots_status_name(int32_t status);` returns the name of a status, such as `"no_sign_change"`, or `"unknown"`. The text is static. Do not free it.
- `const char *rm_roots_version(void);` returns the version of the core as a static text. Do not free it.
- Each of the nine functions above has `rm_roots_<name>_detail` and `rm_roots_<name>_detail_f32` (see Errors).

## Errors

Every solver returns an `int32_t` status. Read the status before you read the output. Status 0 writes the output. Status 4 writes the best estimate, and `value` is NaN and `stop` is 0: it is not a successful stop. Any other status leaves the output as it was.

| Status | Constant | Cause | What to correct |
|---|---|---|---|
| 0 | `RM_ROOTS_OK` | Success. | Nothing. |
| 1 | `RM_ROOTS_NO_SIGN_CHANGE` | The bracket has no sign change. | Give a bracket with a sign change. |
| 2 | `RM_ROOTS_NON_FINITE_VALUE` | Your callback gave NaN or infinity. | Correct the callback. |
| 3 | `RM_ROOTS_INVALID_INPUT` | An input or an option is not valid. | Give finite ends and valid options. |
| 4 | `RM_ROOTS_ITERATION_LIMIT` | The search used `max_iter` iterations. | Raise `max_iter` or the tolerance. |
| 5 | `RM_ROOTS_NULL_POINTER` | A required pointer or callback is null. | Give a valid pointer. |
| 6 | `RM_ROOTS_PANIC` | The library caught an internal panic. | Report it as a fault. |
| 7 | `RM_ROOTS_UNKNOWN_ERROR` | The core gave an error that is not known. | Report it as a fault. |

The `stop` field of a result has these values:

| Stop | Constant | Meaning |
|---|---|---|
| 0 | `RM_ROOTS_STOP_NONE` | No successful stop reason (a partial result). |
| 1 | `RM_ROOTS_STOP_EXACT_ZERO` | The computed function value is exactly zero. |
| 2 | `RM_ROOTS_STOP_TOLERANCE` | The bracket meets the tolerance. |
| 3 | `RM_ROOTS_STOP_NO_PROGRESS` | The bracket ends are neighbouring floats. |

### Error details

Each of `bisect`, `brent`, `toms748`, `chandrupatla`, `itp`, `ridders`, `newton`, `halley` and `expand_bracket` has `rm_roots_<name>_detail` and `rm_roots_<name>_detail_f32` (18 functions). They take the same arguments and one more at the end: `rm_roots_error *detail` or `rm_roots_error_f32 *detail`. The status and the output are the same as for the plain function.

```c
typedef struct rm_roots_error {
    int32_t status; double x; double value; double lo; double hi;
    double f_lo; double f_hi; char reason[64];
} rm_roots_error;
```

`rm_roots_error_f32` has `float` in place of the six `double` fields. A null `detail` is allowed. A non-null `detail` must be aligned and writable during the call. The library writes it once before it returns, for every status, including 5. The six numbers start as NaN and the 64 bytes of `reason` start as 0. Then the library writes these fields:

| Status | Fields written |
|---|---|
| 0 | `status` only |
| 1 | `status`, `lo`, `hi`, `f_lo`, `f_hi` |
| 2 | `status`, `x`, `value` |
| 3 | `status`, `reason` |
| 4 | `status`, `x` (the best estimate), `lo`, `hi` |
| 5, 6, 7 | `status` only |

`reason` is a text of at most 63 bytes, ended by a 0 byte.

### Pointer, panic and thread rules

- A null callback, `options` or `out` gives status 5. `ctx` can be null.
- Pointers that are not null must be aligned and valid for their type. `options` must be filled and readable. `out` must be writable.
- The library catches a Rust panic in a solver and returns status 6 without a write to `out`. A panic that aborts cannot be caught.
- The library has no global state. Calls on separate data can run at the same time. Your callback and `ctx` must be safe for the threads that use them. You must prevent data races on `options`, `out` and your callback data.

## Number types

- `double` is a 64-bit decimal number. `float` is a 32-bit decimal number. The `_f32` functions use `float` everywhere, including the settings and the result.
- Counts (`iterations`, `evaluations`, `max_iter`, `max_steps`) are `uint32_t`. A status and a `stop` are `int32_t`.
- The settings `rm_roots_options` have `xtol`, `rtol` and `max_iter`. The defaults are `xtol` = 2e-12 (rounded to the type), `rtol` = 4 times the machine epsilon of the type, and `max_iter` = 100.
- Forms. The plain function takes `double`. The `_f32` form takes and gives `float`. The list of the forms is `docs/number-forms.tsv`; the C part of it is `docs/c-number-forms.tsv`, which `tools/gen_c_number_forms.py` writes. A form with `-` in the list does not exist in the C library.
- The `_ratio` form (struct `rm_ratio`) and the `_i64` form (`int64_t`) do not exist in this library now, because the list has `-` for each function: every solver takes a callback, and a function with a list or a structure as input would need memory that the library allocates. The reason of each function is in `docs/c-number-forms.tsv`. The `_i64` form is needed for one reason when it comes: C changes an `int64_t` to `double` with no message, also above 2^53, and an `int32_t` goes into `_i64` with no loss.
- Example of the `_f32` form: `rm_roots_bisect_f32(f, NULL, 0.0f, 2.0f, &options, &result)` with `f(x) = x * x - 2` and the result of `rm_roots_options_default_f32`; printing `result.root` with `%.5f` gives `1.41421`. A bound above the range of `float` (1e39 is infinity) gives an error status and no root.
- Functions with no `_f32` form: the counting and isolation functions (`rm_roots_count_real_roots` and the like, `rm_roots_root_bound`, `rm_roots_real_roots`) take integer or rational coefficients, and the list has `-` for them. The batch functions and `attach_derivative` have no C function.
- The library owns no memory that you must free. You own every struct and every `ctx` that you pass. The texts from `rm_roots_status_name` and `rm_roots_version` are static: do not free them.

## Accuracy

The C library gives the same bits as the Rust crate. We compared 204 test problems, in `double` and in `float`, bit by bit: each root, value, bracket, status and count. The largest difference is 0 bits.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-roots/blob/main/CHANGELOG.md). The C library has no release in a package registry. These changes are in the repository:

### Unreleased

- The C library counts and isolates the real roots of an integer polynomial: `rm_roots_count_real_roots`, `rm_roots_real_roots` and 10 more, with the new status 8 `RM_ROOTS_OVERFLOW`.
- The C library has functions that give the details of an error: `rm_roots_error`, `rm_roots_error_f32` and the `rm_roots_<name>_detail` functions.

## Count and isolate real roots (integer polynomials)

These functions give the exact number of distinct real roots of a polynomial with integer coefficients, one interval for each root, and the refined roots. The plain call comes first: `rm_roots_count_real_roots` and `rm_roots_real_roots`.

- **Inputs:** the coefficients are an `int64_t` array `c` and its length `n`, constant term first, degree at most 30. The unit of `c[i]` is the unit of `p` divided by the unit of `x` to the power `i`. Intervals are arrays of pairs of `double` (`lo`, `hi`), in the unit of `x`; an interval is `(lo, hi]`. Every function takes a last argument `detail` (a `rm_roots_error *`, may be null).
- **Result:** the return value is a status. On status 0 the library writes the result: a count (`uint32_t`), a `double` bound, or `count` items in a buffer that you own (`pairs`, or `rm_roots_refined` with `root` and `width`).
- **Errors:** status 3 `RM_ROOTS_INVALID_INPUT`: degree above 30, an empty or zero polynomial, or a buffer that is too small (the text is in `detail->reason`). Status 5: a null pointer. Status 8 `RM_ROOTS_OVERFLOW`: the exact integer arithmetic did not fit in 128 bits; the library never gives a wrong count. A C callback is not used here, so no error can cross the call.

```c
int32_t rm_roots_count_real_roots(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_positive_roots(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_negative_roots(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_has_multiple_root(const int64_t *c, size_t n, int32_t *out, rm_roots_error *detail);
int32_t rm_roots_sign_changes(const int64_t *c, size_t n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_root_bound(const int64_t *c, size_t n, double *out, rm_roots_error *detail);
int32_t rm_roots_count_real_roots_rational(const int64_t *num, size_t num_n, const int64_t *den, size_t den_n, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_real_roots_in(const int64_t *c, size_t n, int64_t a_num, int64_t a_den, int64_t b_num, int64_t b_den, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_count_real_roots_in_rational(const int64_t *num, size_t num_n, const int64_t *den, size_t den_n, int64_t a_num, int64_t a_den, int64_t b_num, int64_t b_den, uint32_t *out, rm_roots_error *detail);
int32_t rm_roots_isolate_real_roots(const int64_t *c, size_t n, double *pairs, size_t cap, size_t *count, rm_roots_error *detail);
int32_t rm_roots_refine_real_roots(const int64_t *c, size_t n, const double *pairs, size_t m, double tolerance, rm_roots_refined *out, size_t cap, size_t *count, rm_roots_error *detail);
int32_t rm_roots_real_roots(const int64_t *c, size_t n, rm_roots_refined *out, size_t cap, size_t *count, rm_roots_error *detail);
```

Not in the C library: `sturm_sequence` and `square_free_part`. Their results are 128-bit integers, which the C ABI does not carry. There is no `_f32` form: the input is `int64_t`. Example, `x^3 - 3x + 1`:

```c
#include "ricemath_roots.h"
#include <stdio.h>

int main(void) {
    const int64_t c[4] = {1, -3, 0, 1}; /* x^3 - 3x + 1, constant term first */
    uint32_t n = 0;
    rm_roots_refined roots[31];
    size_t k = 0;
    if (rm_roots_count_real_roots(c, 4, &n, NULL) != RM_ROOTS_OK) return 1;
    printf("real roots: %u\n", n);
    if (rm_roots_real_roots(c, 4, roots, 31, &k, NULL) != RM_ROOTS_OK) return 1;
    for (size_t i = 0; i < k; i++) printf("root %zu: %.9f\n", i, roots[i].root);
    return 0;
}
```

```text
real roots: 3
root 0: -1.879385242
root 1: 0.347296355
root 2: 1.532088886
```

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-roots/issues).

## Technical notes

- The C library in `capi/` is a thin layer over the Rust `ricemath-roots` crate. It has no algorithm of its own. The header is [capi/include/ricemath_roots.h](https://github.com/ricemath/ricemath-roots/blob/main/capi/include/ricemath_roots.h).
- A `no_std` build of the C library for microcontrollers is not made yet. The Rust core supports `no_std`.
- The repository compiles the examples of this page, runs them against the static and the shared library, and compares the output with the blocks above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-roots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
