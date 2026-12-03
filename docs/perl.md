# Perl

## Status

Parts 1 to 4 are done: the FFI::Platypus distribution, every solver for both
precisions, fixture and catalog replay with equal bits, and this guide with a
checked example and a distribution tarball check. `Math::RiceMath::Roots`
version 0.1.0 is not on CPAN. Nothing is published.

## Why FFI::Platypus

Route B of the owner decision uses FFI::Platypus to call the existing
[C library](c-api.md), with no new solver code or Rust dependency. Compared
with XS, FFI::Platypus avoids a compiled Perl extension and its Perl ABI build
step; XS could offer tighter Perl integration but would require that extension
and its build maintenance.

## Setup

From the repository root, build the shared C library:

```sh
cargo build --release -p ricemath-roots-capi
```

Install FFI::Platypus 2.x from system packages, or into a local Perl library:

```sh
cpanm --local-lib ~/perl5 FFI::Platypus
```

For a local installation, activate its environment (for example,
`eval "$(perl -I ~/perl5/lib/perl5 -Mlocal::lib)"`), then run:

```sh
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` makes the source module importable. The default library is
`target/release/libricemath_roots_capi.so` on Linux, or the corresponding
`.dylib` on macOS. Set `RICEMATH_ROOTS_LIB` before loading the module to select
another shared library:

```sh
RICEMATH_ROOTS_LIB=/path/to/libricemath_roots_capi.so perl -Iperl/lib perl/examples/example.pl
```

The module checks that the native version matches the distribution version.
FFI::Platypus is its only runtime dependency outside the Perl standard library.
Test2::V0 is needed only for tests.

## API

Import functions explicitly with `use Math::RiceMath::Roots qw(bisect brent);`.
Nothing is exported by default. Unsuffixed functions use f64. Every `_f32` twin
uses f32 at the C boundary: inputs, options and callback outputs round to f32,
and result numbers are returned as Perl scalars. The table lists all exports;
C names in the third column select the matching precision.

| Perl f64 | Perl f32 | C f64 / C f32 | Perl arguments | Result |
|---|---|---|---|---|
| `bisect` | `bisect_f32` | `rm_roots_bisect_detail` / `rm_roots_bisect_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `brent` | `brent_f32` | `rm_roots_brent_detail` / `rm_roots_brent_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `toms748` | `toms748_f32` | `rm_roots_toms748_detail` / `rm_roots_toms748_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `chandrupatla` | `chandrupatla_f32` | `rm_roots_chandrupatla_detail` / `rm_roots_chandrupatla_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `itp` | `itp_f32` | `rm_roots_itp_detail` / `rm_roots_itp_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `ridders` | `ridders_f32` | `rm_roots_ridders_detail` / `rm_roots_ridders_detail_f32` | `$f, $a, $b, %opt` | root hash reference |
| `newton` | `newton_f32` | `rm_roots_newton_detail` / `rm_roots_newton_detail_f32` | `$f, $a, $b, $x0, %opt` | root hash reference |
| `halley` | `halley_f32` | `rm_roots_halley_detail` / `rm_roots_halley_detail_f32` | `$f, $a, $b, $x0, %opt` | root hash reference |
| `expand_bracket` | `expand_bracket_f32` | `rm_roots_expand_bracket_detail` / `rm_roots_expand_bracket_detail_f32` | `$f, $a, $b, factor => 2, max_steps => 60` | bracket hash reference |
| `default_options` | `default_options_f32` | `rm_roots_options_default` / `rm_roots_options_default_f32` | none | options hash reference |

A scalar callback is a code reference returning the function value. Newton's
callback returns the list `($value, $d1)`; Halley's returns
`($value, $d1, $d2)`. Each invocation counts as one evaluation, including one
that returns derivatives. Nonfinite derivatives trigger a safeguarded
bisection step. Nonfinite function values raise an error.

Endpoints may be in either order. Solvers need a sign change or an endpoint
zero; continuity and absence of poles inside the interval are the caller's
responsibility. For Newton and Halley, choose `$x0` inside the bracket.
Expansion grows about the centre with `factor > 1`; it finds a bracket to
pass to a solver, rather than a root.

A root hash has `root`, `value`, `lo`, `hi`, `iterations`, `evaluations` and
`stop`. `value` is the function value computed at `root`. The stop strings are
`exact_zero`, `tolerance` and `no_progress`; the last means adjacent floating
point endpoints. A bracket hash has `lo`, `hi`, `f_lo`, `f_hi`, `evaluations`.

The fresh options hashes contain `xtol`, `rtol`, `max_iter`. Defaults are
`2e-12` rounded to the selected type, `4 * EPSILON` of that type, and `100`.
Pass overrides as key/value pairs, such as `bisect($f, 0, 2, max_iter => 200)`.
Tolerance termination tests bracket width `<= xtol + rtol * abs(root)`.
Tolerances must be finite and nonnegative; `max_iter` must be positive.
Counts cross the C boundary as uint32; keep `max_iter` and `max_steps` within
that range. Unknown option names are caller errors and croak with a message.
The expansion options default to `factor => 2, max_steps => 60`.

## Errors

Catch exceptions with `eval`, save `$@` immediately, and test its class with
`->isa`. The five subclasses of `Math::RiceMath::Roots::Error` are:

| Class suffix (under `Math::RiceMath::Roots::Error::`) | Fields/accessors |
|---|---|
| `NoSignChange` | `lo`, `hi`, `f_lo`, `f_hi` |
| `NonFiniteValue` | `x`, `value` |
| `InvalidInput` | `reason` |
| `IterationLimit` | `best`, `lo`, `hi`, `iterations`, `evaluations` |
| `LibraryNotFound` | `message`, naming the selected and default library paths |

Native solver errors also provide `status`, `status_name` and `message`;
stringification returns `message`. Statuses 1 to 4 correspond to the first
four classes above. Other native statuses use the base error class.
`LibraryNotFound` occurs during module loading when the library file is absent;
it has no native solver status. An existing but unloadable library can also
produce an FFI loader error. Iteration-limit fields describe a partial estimate,
not a successful root result.

A `die` in a callback reaches the caller with its original string or exception
object. The wrapper catches it inside the Perl callback, saves the first
exception for that call, returns NaN to C, then rethrows after C returns.
A Perl exception must not unwind through the C library and Rust stack: the
foreign call frames do not support Perl's exception mechanism. Too few callback
return values or nonnumeric values likewise produce a saved caller error.

## Bits

Results are the Rust solver's bits, passed through the C ABI. The native
catalog replay in `perl/t/10-replay.t` checks both precisions, all solvers and
expansion: float bits, brackets, counts, stop reasons and error statuses,
including partial estimates. It also checks the generated fixtures against
the independent route tolerances and replays Perl arithmetic callbacks.

The user's Perl function is the user's: Perl's `exp` uses the host C library,
which can differ in the last bit from Rust's `libm`. Such callbacks can give
different results from the Rust catalog. For f32, Perl callbacks calculate
with Perl numbers and round their outputs to f32 at the boundary; this can
differ from doing every intermediate arithmetic operation in f32.

## Lint and tests

`tools/gate.sh` runs `perl -c` on modules, tests and `Makefile.PL`, and
podchecker on module POD. It runs perlcritic with `perl/.perlcriticrc` at
severity 3 and checks that perltidy with `perl/.perltidyrc` produces no change.
Lint exceptions use `## no critic (Policy::Name) -- reason`.
The gate runs `prove -I perl/lib -r perl/t` with Test2::V0, building the C
library with its test-only catalog feature for the fixture and catalog replay.
The example is executed by `perl/t/20-docs.t`, which checks its source and
output against this document and checks that every export is documented.
Check the example's syntax and style directly with:

```sh
perl -Iperl/lib -c perl/examples/example.pl
perlcritic --profile perl/.perlcriticrc perl/examples/example.pl
perltidy --profile=perl/.perltidyrc -st perl/examples/example.pl
```

`perl/t/21-dist.t` copies the distribution into a system temporary directory,
runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks for
`Math-RiceMath-Roots-0.1.0.tar.gz`. It skips with a reason if `make` is absent.
The temporary directory is cleaned automatically; no build or tarball is left
in the checkout. Neither command publishes to CPAN.

## Example

The complete script is [perl/examples/example.pl](../perl/examples/example.pl).
It solves `x*x - 2` on `[0, 2]` with bisection, Brent and safeguarded Newton
(with derivative `2*x` and start `1`), expands `[0, 1]` for the same function,
and catches the no-sign-change error for `x*x + 1` on `[-1, 1]`.
The error line has the same text as the matching Python example line.

```perl
#!/usr/bin/env perl
# Copyright (c) 2026 Kevin J. Rice
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Roots qw(bisect brent newton expand_bracket);

my $square = sub { my ($x) = @_; return $x * $x - 2; };
for my $name (qw(bisect brent)) {
    my $solve  = Math::RiceMath::Roots->can($name);
    my $result = $solve->( $square, 0, 2 );
    printf "%s: root=%.12g iterations=%d evaluations=%d stop=%s\n",
        $name, @{$result}{qw(root iterations evaluations stop)};
}
my $result = newton( sub { my ($x) = @_; return ( $x * $x - 2, 2 * $x ); }, 0, 2, 1 );
printf "newton: root=%.12g iterations=%d evaluations=%d stop=%s\n",
    @{$result}{qw(root iterations evaluations stop)};
my $bracket = expand_bracket( $square, 0, 1 );
printf "expand_bracket: lo=%.12g hi=%.12g evaluations=%d\n", @{$bracket}{qw(lo hi evaluations)};
my $ok = eval {
    bisect( sub { my ($x) = @_; return $x * $x + 1; }, -1, 1 );
    1;
};
my $error = $@;
if ( !$ok ) {
    croak $error if !ref($error) || !$error->isa('Math::RiceMath::Roots::Error::NoSignChange');
    printf "bisect: status=%d (%s) f(lo)=%.12g f(hi)=%.12g\n",
        $error->status, $error->status_name, $error->f_lo, $error->f_hi;
}
else { croak 'Expected NoSignChange'; }
```

<!-- expected output of perl/examples/example.pl -->
```text
bisect: root=1.41421356237 iterations=40 evaluations=42 stop=tolerance
brent: root=1.41421356237 iterations=16 evaluations=18 stop=tolerance
newton: root=1.41421356237 iterations=36 evaluations=38 stop=tolerance
expand_bracket: lo=-0.5 hi=1.5 evaluations=4
bisect: status=1 (no_sign_change) f(lo)=2 f(hi)=2
```
