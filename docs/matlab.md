# MATLAB and Octave

## Status

Parts 1 to 3 are done: all solvers, both precisions, fixture and catalog replay,
a checked example, and a tested package. Nothing is published. Namespace: `ricemath.roots`.

## Build with Octave

From the repository root with Octave 8+ and `mkoctfile`, link statically on Linux:

```sh
cargo build --release -p ricemath-roots-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_core.c matlab/generated/ricemath_roots_mex.c target/release/libricemath_roots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_roots_mex.mex
```

At the Octave prompt, use absolute paths because `run` changes directories:

```octave
addpath(fullfile(pwd(), 'matlab'), fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
```

Alternatively, build and install a binary Octave package:

```octave
addpath(fullfile(pwd(), 'matlab/pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_roots_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-roots');
r = ricemath.roots.brent(@(x) x.^2 - 2, 0, 2);
```

`build_pkg(out_dir, mex_file)` requires an existing output parent outside the repository.
It stages the namespace, supplied MEX, metadata, and both licenses under `out_dir`,
writes `ricemath-roots-0.1.0.tar.gz`, then removes staging. Octave requires `COPYING`
(a copy of the MIT license). The version must match `Cargo.toml`. Rebuild for each
platform and Octave ABI. Installation is offline; remove with `pkg uninstall -local ricemath-roots`.

## Build with MATLAB

After the same C library build, at the MATLAB prompt on Linux:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', ...
    'matlab/src/mex_core.c', 'matlab/generated/ricemath_roots_mex.c', ...
    'target/release/libricemath_roots_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_roots_mex');
addpath(fullfile(pwd, 'matlab'), fullfile(pwd, 'target/matlab'));
```

The MATLAB `mex` build and `checkcode` are not run by the gate: no MATLAB licence
is available. The owner should run `checkcode` on the `.m` files and verify `mex`.
Adjust library names and link flags on macOS and Windows; see [the C guide](c-api.md).
The package builder requires Octave.

## API

Use the prefix `ricemath.roots.` for every MATLAB function. The C entries use f64;
each solver also has an `_f32` twin. Use matching `double` (f64) or `single` (f32)
endpoints; result floats retain that type. MATLAB names have no `_f32` suffix.
Newton and Halley require a starting point inside the bracket.

| C function (and `_f32` twin) | MATLAB function | Arguments | Result struct fields |
|---|---|---|---|
| `rm_roots_bisect_detail` | `bisect` | `f, a, b, opts` | root fields below |
| `rm_roots_brent_detail` | `brent` | `f, a, b, opts` | root fields below |
| `rm_roots_toms748_detail` | `toms748` | `f, a, b, opts` | root fields below |
| `rm_roots_chandrupatla_detail` | `chandrupatla` | `f, a, b, opts` | root fields below |
| `rm_roots_itp_detail` | `itp` | `f, a, b, opts` | root fields below |
| `rm_roots_ridders_detail` | `ridders` | `f, a, b, opts` | root fields below |
| `rm_roots_newton_detail` | `newton` | `f, a, b, x_start, opts` | root fields below |
| `rm_roots_halley_detail` | `halley` | `f, a, b, x_start, opts` | root fields below |
| `rm_roots_expand_bracket_detail` | `expand_bracket` | `f, a, b, factor, max_steps` | `lo, hi, f_lo, f_hi, evaluations` |
| `rm_roots_options_default` | `default_options` | optional `'double'` or `'single'` | `xtol, rtol, max_iter` |
| `rm_roots_version` (no f32 twin) | `version` | none | core version string |

Root fields are `root, value, lo, hi, iterations, evaluations, stop`.
`value` is the function value computed during the run; counts are `uint32`.
`stop` is text: `exact_zero`, `tolerance`, or `no_progress` (adjacent floats).
Options are optional, with defaults `xtol=2e-12`, `rtol=4*eps` of the type and
`max_iter=100`. Change fields of the struct from `default_options` to override
them. Tolerance tests bracket width against `xtol + rtol * abs(root)`.
`max_iter` must be positive and fit uint32. Expansion requires both `factor > 1`
and a uint32-compatible `max_steps`; it expands about the centre.
Endpoints may be reversed. Solvers require a sign change or an endpoint zero.
Continuity and the absence of poles are the caller's responsibility.

In the one-output form, `r = ricemath.roots.brent(...)` returns a result or
throws an error. In the two-output form, `[r, err] = ricemath.roots.brent(...)`,
success returns the result and `err=[]`; a core failure returns `r=[]` and an
error struct. This form applies to every solver except `bisect`, whose current
wrapper accepts only one output. Callback exceptions and wrapper input checks
still throw with two outputs.

Core errors have identifiers `ricemath:roots:<status_name>`. Error structs have
`status`, `status_name`, and `message`, plus fields according to the status:

| Status name | Code | Additional fields |
|---|---|---|
| `no_sign_change` | 1 | `lo, hi, f_lo, f_hi` |
| `non_finite_value` | 2 | `x, value` |
| `invalid_input` | 3 | `reason` |
| `iteration_limit` | 4 | `best, lo, hi, iterations, evaluations` |
| `null_pointer`, `panic`, `unknown_error` | 5, 6, 7 | none |

Iteration-limit data describes a partial estimate, not a successful root.
Malformed gateway inputs also use `ricemath:roots:invalid_input`.
Wrong callback output shapes use `ricemath:roots:callback_result`.

## Callbacks

Callbacks return a real numeric scalar, with `[value, d1]` for Newton or
`[value, d1, d2]` for Halley; use `deal` for anonymous callbacks. Each invocation
counts as one evaluation. Nonfinite function values are errors; nonfinite
derivatives cause a safeguarded bisection step.

The callback guard saves the first user exception and supplies NaN to the library.
After the library returns, it rethrows the error with its identifier; user exceptions
never unwind through the library. Nested calls have separate exception state.
Ctrl-C during a long callback is a known limit outside this exception contract.

## Bits

Results are the Rust bits: the gateway converts C structs to MATLAB structs.
The user's function is the user's: transcendental functions and arithmetic order
can differ from Rust's `libm`, changing roots or counts. With `single` endpoints,
callback results round to f32; computing in double then rounding can differ
from computing entirely in single.

The gate replays the native catalog through the test MEX, checking equal bits,
counts, stop reasons and statuses for every solver in both precisions. It also
checks public arithmetic callbacks and the independent fixture routes.

## Lint and tests

The gate runs `mh_style`, `mh_lint`, and `mh_metric --ci` on `matlab/`, using
`matlab/miss_hit.cfg`. A lint exception must include a reason and use
`%| pragma Justify(mh_metric, "metric", "reason");` or
`% mh:ignore_style -- reason`.

Check generated C with `python3 -I tools/matlab/gen_mex.py --check`; never edit it by hand.
The gate lints gateway C, builds the MEX, and runs `matlab/tests/run_tests.m` under Octave,
including all `%!test` blocks and fixture/catalog replay. `test_docs.m` compares script
and output exactly, naming the first differing line, and tests a deliberate mismatch.
`test_pkg.m` builds, installs, loads and calls the package in an isolated Octave process
with temporary prefixes and registries. It removes source paths, uninstalls, and uses
`onCleanup` for cleanup. The new tests take less than one minute.

## Example

The complete [script](../matlab/examples/example.m) uses Brent for the two-output error case.
Shared fields follow the Python example's format; roots use `%.12g` and stops use names.

```matlab
% EXAMPLE Solve a bracketed equation and inspect an error.
% Run after adding matlab/ and the built MEX directory to the path.
% Copyright (c) 2026 Kevin J. Rice
f = @(x) x.^2 - 2;
r = ricemath.roots.bisect(f, 0, 2);
fprintf('bisect: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
r = ricemath.roots.brent(f, 0, 2);
fprintf('brent: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
r = ricemath.roots.newton(@(x) deal(x.^2 - 2, 2 * x), 0, 2, 1);
fprintf('newton: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
b = ricemath.roots.expand_bracket(f, 0, 1, 2, 8);
fprintf('expand_bracket: lo=%.12g hi=%.12g evaluations=%d\n', b.lo, b.hi, b.evaluations);
[r, err] = ricemath.roots.brent(@(x) x.^2 + 1, -1, 1);
fprintf('brent: status=%d (%s) f(lo)=%.12g f(hi)=%.12g\n', ...
        err.status, err.status_name, err.f_lo, err.f_hi);
```

<!-- expected output of matlab/examples/example.m -->
```text
bisect: root=1.41421356237 evaluations=42 stop=tolerance
brent: root=1.41421356237 evaluations=18 stop=tolerance
newton: root=1.41421356237 evaluations=38 stop=tolerance
expand_bracket: lo=-0.5 hi=1.5 evaluations=4
brent: status=1 (no_sign_change) f(lo)=2 f(hi)=2
```
