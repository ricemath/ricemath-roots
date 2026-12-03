# MATLAB and Octave

## Status

Parts 1 to 3 are done: the MEX gateway, every solver in both precisions,
fixture and catalog replay, this guide, a checked example, and a tested Octave
package. Nothing is published. The namespace is `ricemath.roots`.

## Build with Octave

Run from the repository root, with Octave 8 or newer and `mkoctfile` installed.
These Linux commands link the C library statically into the gateway:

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

`build_pkg(out_dir, mex_file)` requires an existing output parent and rejects
output directories inside the repository. It copies the namespace, the supplied
MEX, metadata, and both licenses into temporary staging under `out_dir`, writes
`ricemath-roots-0.1.0.tar.gz` there, and removes staging. `COPYING` is a copy of
the MIT license, as required by Octave. The metadata version must match
`Cargo.toml`. The binary archive is specific to the platform and Octave ABI used
to build the MEX; rebuild for another platform. Installation uses no network.
Use `pkg uninstall -local ricemath-roots` to remove the package.

## Build with MATLAB

After the same C library build, at the MATLAB prompt on Linux:

```matlab-build
mex('-R2018a', '-Icapi/include', '-Imatlab/src', ...
    'matlab/src/mex_core.c', 'matlab/generated/ricemath_roots_mex.c', ...
    'target/release/libricemath_roots_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_roots_mex');
addpath(fullfile(pwd, 'matlab'), fullfile(pwd, 'target/matlab'));
```

The MATLAB `mex` build and `checkcode` are not run by the gate: the build hosts
have no MATLAB licence. Run `checkcode` on the `.m` files as an owner-side check.
The command above is unverified with MATLAB. Library names and system link
flags need adjustment on macOS and Windows; see [the C library guide](c-api.md).
The Octave package builder runs under Octave, rather than MATLAB.

## API

Call every function below with the prefix `ricemath.roots.`. The C entries
listed use f64; each solver entry also has an `_f32` suffix. Pass `double`
endpoints for f64 or `single` endpoints for f32. Both endpoints must have the
same type; result floats retain that type. There are no separate MATLAB
`_f32` names. Newton and Halley also take a starting point inside the bracket.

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

A scalar callback returns a real numeric scalar. Newton needs two outputs,
`[value, d1]`; Halley needs three, `[value, d1, d2]`. For anonymous callbacks,
use `deal`, as the example does. One callback invocation counts as one
evaluation even when it returns derivatives. Nonfinite function values are
errors; nonfinite derivatives cause a safeguarded bisection step.

The MATLAB guard catches a user error, supplies NaN to the library, and saves
the first exception for that call. After the library returns, it rethrows the
saved error with its identifier. User exceptions never unwind through the
library. Nested calls have separate exception state. Ctrl-C during a long
callback is a known limit: an asynchronous interruption is outside this guard's
ordinary exception contract.

## Bits

Results are the Rust bits: the MEX gateway only converts C structs to MATLAB
structs. The user's function is the user's: MATLAB or Octave transcendental
functions and arithmetic order can differ from Rust's `libm`. This can change
callback values and consequently roots or counts. With `single` endpoints,
callback results are rounded to f32; calculating a callback in double and then
rounding can differ from calculating entirely in single.

The gate replays the native catalog through the test MEX, checking equal bits,
counts, stop reasons and statuses for every solver in both precisions. It also
checks public arithmetic callbacks and the independent fixture routes.

## Lint and tests

The gate runs `mh_style`, `mh_lint`, and `mh_metric --ci` on `matlab/`, using
`matlab/miss_hit.cfg`. A lint exception must include a reason and use
`%| pragma Justify(mh_metric, "metric", "reason");` or
`% mh:ignore_style -- reason`.

The generated gateway check is `python3 -I tools/matlab/gen_mex.py --check`;
never edit the generated C file by hand. The gate runs the gateway C lint,
builds the MEX, then runs `matlab/tests/run_tests.m` under Octave. Its `%!test`
blocks cover all test files, including the fixture and catalog replay.
`test_docs.m` compares this guide's script and output exactly, and names the
first differing line. It also tests a deliberate output mismatch.
`test_pkg.m` builds, installs, loads and calls the package from temporary
prefixes and registry files in an isolated Octave process. It removes source
paths before calling the installed solver, uninstalls the package, and cleans
up with `onCleanup`. The new tests take less than one minute.

## Example

The complete script is [matlab/examples/example.m](../matlab/examples/example.m).
Its two-output error case uses Brent. The error fields use the same text and
format as the Python example where the two show the same information; roots
here use `%.12g` and stop reasons are names.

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
