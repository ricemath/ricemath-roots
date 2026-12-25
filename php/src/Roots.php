<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/**
 * Root finding through the ricemath roots C library, with the PHP FFI extension.
 *
 * Every method is static. Each solver has a double method and an F32 method (the C library
 * rounds the F32 values to single precision). Callbacks run on the calling thread.
 */
final class Roots
{
    private const BRACKETING = ['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders'];
    private const MAX_UINT32 = 4294967295;

    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** The C functions that this package calls (all of them end in _detail, except these three). */
    public static function nativeFunctions(): array
    {
        $names = ['rm_roots_status_name', 'rm_roots_version'];
        foreach (['', '_f32'] as $sfx) {
            $names[] = "rm_roots_options_default{$sfx}";
            $names[] = "rm_roots_system_options_default{$sfx}";
            $names[] = "rm_roots_solve_system{$sfx}";
            $names[] = "rm_roots_solve_system_with_jacobian{$sfx}";
            foreach ([...self::BRACKETING, 'newton', 'halley', 'expand_bracket'] as $n) {
                $names[] = "rm_roots_{$n}_detail{$sfx}";
            }
        }
        sort($names);
        return $names;
    }

    private static function declarations(): string
    {
        $s = 'typedef struct rm_roots_error { int32_t status; double x; double value; double lo; double hi;'
            . ' double f_lo; double f_hi; char reason[64]; } rm_roots_error;'
            . 'typedef struct rm_roots_error_f32 { int32_t status; float x; float value; float lo; float hi;'
            . ' float f_lo; float f_hi; char reason[64]; } rm_roots_error_f32;';
        foreach (['' => 'double', '_f32' => 'float'] as $q => $t) {
            $s .= "typedef {$t} (*rm_roots_fn{$q})({$t} x, void *ctx);"
                . "typedef void (*rm_roots_fn_d1{$q})({$t} x, void *ctx, {$t} *value, {$t} *d1);"
                . "typedef void (*rm_roots_fn_d2{$q})({$t} x, void *ctx, {$t} *value, {$t} *d1, {$t} *d2);"
                . "typedef struct rm_roots_options{$q} { {$t} xtol; {$t} rtol; uint32_t max_iter; } rm_roots_options{$q};"
                . "typedef struct rm_roots_result{$q} { {$t} root; {$t} value; {$t} lo; {$t} hi;"
                . " uint32_t iterations; uint32_t evaluations; int32_t stop; } rm_roots_result{$q};"
                . "typedef struct rm_roots_bracket{$q} { {$t} lo; {$t} hi; {$t} f_lo; {$t} f_hi;"
                . " uint32_t evaluations; } rm_roots_bracket{$q};"
                . "int32_t rm_roots_options_default{$q}(rm_roots_options{$q} *out);";
            $tail = "const rm_roots_options{$q} *options, rm_roots_result{$q} *out, rm_roots_error{$q} *detail);";
            foreach (self::BRACKETING as $n) {
                $s .= "int32_t rm_roots_{$n}_detail{$q}(rm_roots_fn{$q} f, void *ctx, {$t} a, {$t} b, {$tail}";
            }
            $s .= "int32_t rm_roots_newton_detail{$q}(rm_roots_fn_d1{$q} f, void *ctx, {$t} a, {$t} b, {$t} x0, {$tail}"
                . "int32_t rm_roots_halley_detail{$q}(rm_roots_fn_d2{$q} f, void *ctx, {$t} a, {$t} b, {$t} x0, {$tail}"
                . "int32_t rm_roots_expand_bracket_detail{$q}(rm_roots_fn{$q} f, void *ctx, {$t} a, {$t} b,"
                . " {$t} factor, uint32_t max_steps, rm_roots_bracket{$q} *out, rm_roots_error{$q} *detail);"
                . "typedef int32_t (*rm_roots_system_fn{$q})(const {$t} *x, {$t} *out, void *ctx);"
                . "typedef struct rm_roots_system_options{$q} { {$t} f_tol; {$t} x_tol; uint32_t max_evals;"
                . " const {$t} *scale; const {$t} *step; } rm_roots_system_options{$q};"
                . "typedef struct rm_roots_system_result{$q} { {$t} residual; {$t} condition; uint32_t iterations;"
                . " uint32_t evaluations; uint32_t jacobian_evaluations; int32_t stop; } rm_roots_system_result{$q};"
                . "int32_t rm_roots_system_options_default{$q}(rm_roots_system_options{$q} *out);"
                . "int32_t rm_roots_solve_system{$q}(rm_roots_system_fn{$q} f, void *ctx, uint32_t n, {$t} *x,"
                . " {$t} *fx, const rm_roots_system_options{$q} *options, {$t} *work, uint32_t work_len,"
                . " rm_roots_system_result{$q} *out, rm_roots_error{$q} *detail);"
                . "int32_t rm_roots_solve_system_with_jacobian{$q}(rm_roots_system_fn{$q} f,"
                . " rm_roots_system_fn{$q} jac, void *ctx, uint32_t n, {$t} *x, {$t} *fx,"
                . " const rm_roots_system_options{$q} *options, {$t} *work, uint32_t work_len,"
                . " rm_roots_system_result{$q} *out, rm_roots_error{$q} *detail);";
        }
        return $s . 'uint32_t rm_roots_system_work_len(uint32_t n);' . 'const char *rm_roots_status_name(int32_t status); const char *rm_roots_version(void);';
    }

    private static function libraryFile(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_roots_capi.dll',
            'Darwin' => 'libricemath_roots_capi.dylib',
            default => 'libricemath_roots_capi.so',
        };
    }

    /** Load the C library: RICEMATH_ROOTS_LIB, else lib/ in the package, else the system search. */
    private static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new RootsException(ErrorKind::Library, reason: 'the PHP ffi extension is not loaded');
        }
        $file = self::libraryFile();
        $candidates = [];
        $env = getenv('RICEMATH_ROOTS_LIB');
        if (is_string($env) && $env !== '') {
            $candidates[] = $env;
        }
        $packaged = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . $file;
        if (is_file($packaged)) {
            $candidates[] = $packaged;
        }
        $candidates[] = $file;
        $failures = [];
        foreach ($candidates as $path) {
            try {
                return self::$ffi = \FFI::cdef(self::declarations(), $path);
            } catch (\Throwable $e) {
                $failures[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new RootsException(ErrorKind::Library, reason: substr(
            'cannot load ' . $file . '; is ffi.enable on? tried: ' . implode('; ', $failures),
            0,
            1000,
        ));
    }

    /** The default options of the C library (double). */
    public static function optionsDefault(): Options
    {
        return self::defaults('');
    }

    /** The default options of the C library (float). */
    public static function optionsDefaultF32(): Options
    {
        return self::defaults('_f32');
    }

    private static function defaults(string $q): Options
    {
        $ffi = self::ffi();
        $out = $ffi->new("rm_roots_options{$q}");
        $status = $ffi->{"rm_roots_options_default{$q}"}(\FFI::addr($out));
        if ($status !== 0) {
            throw new RootsException(ErrorKind::fromStatus($status));
        }
        return new Options((float) $out->xtol, (float) $out->rtol, (int) $out->max_iter);
    }

    /** The static status name of the C library for a status code. */
    public static function statusName(int $status): string
    {
        return (string) self::ffi()->rm_roots_status_name($status);
    }

    /** The version string of the C library. */
    public static function version(): string
    {
        return (string) self::ffi()->rm_roots_version();
    }

    /** @param callable(float): float $f */
    public static function bisect(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('bisect', '', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function bisectF32(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('bisect', '_f32', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function brent(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('brent', '', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function brentF32(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('brent', '_f32', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function toms748(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('toms748', '', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function toms748F32(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('toms748', '_f32', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function chandrupatla(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('chandrupatla', '', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function chandrupatlaF32(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('chandrupatla', '_f32', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function itp(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('itp', '', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function itpF32(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('itp', '_f32', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function ridders(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('ridders', '', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): float $f */
    public static function riddersF32(callable $f, float $a, float $b, ?Options $options = null): Result
    {
        return self::solve('ridders', '_f32', 0, $f, $a, $b, null, $options);
    }

    /** @param callable(float): Derivatives $f */
    public static function newton(callable $f, float $a, float $b, float $x0, ?Options $options = null): Result
    {
        return self::solve('newton', '', 1, $f, $a, $b, $x0, $options);
    }

    /** @param callable(float): Derivatives $f */
    public static function newtonF32(callable $f, float $a, float $b, float $x0, ?Options $options = null): Result
    {
        return self::solve('newton', '_f32', 1, $f, $a, $b, $x0, $options);
    }

    /** @param callable(float): Derivatives $f */
    public static function halley(callable $f, float $a, float $b, float $x0, ?Options $options = null): Result
    {
        return self::solve('halley', '', 2, $f, $a, $b, $x0, $options);
    }

    /** @param callable(float): Derivatives $f */
    public static function halleyF32(callable $f, float $a, float $b, float $x0, ?Options $options = null): Result
    {
        return self::solve('halley', '_f32', 2, $f, $a, $b, $x0, $options);
    }

    /** @param callable(float): float $f */
    public static function expandBracket(callable $f, float $a, float $b, float $factor, int $maxSteps): Bracket
    {
        return self::expand('', $f, $a, $b, $factor, $maxSteps);
    }

    /** @param callable(float): float $f */
    public static function expandBracketF32(callable $f, float $a, float $b, float $factor, int $maxSteps): Bracket
    {
        return self::expand('_f32', $f, $a, $b, $factor, $maxSteps);
    }

    /** The most unknowns of a system. */
    public const MAX_UNKNOWNS = 50;

    /** The length of the work array for n unknowns: 2 n^2 + 11 n, or 0 for n outside 1 to 50. */
    public static function systemWorkLen(int $n): int
    {
        return $n < 0 || $n > self::MAX_UINT32 ? 0 : (int) self::ffi()->rm_roots_system_work_len($n);
    }

    /** The default system options of the C library (double). No scale and no step. */
    public static function systemOptionsDefault(): SystemOptions
    {
        return self::systemDefaults('');
    }

    /** The default system options of the C library (float). */
    public static function systemOptionsDefaultF32(): SystemOptions
    {
        return self::systemDefaults('_f32');
    }

    private static function systemDefaults(string $q): SystemOptions
    {
        $ffi = self::ffi();
        $out = $ffi->new("rm_roots_system_options{$q}");
        $status = $ffi->{"rm_roots_system_options_default{$q}"}(\FFI::addr($out));
        if ($status !== 0) {
            throw new RootsException(ErrorKind::fromStatus($status));
        }
        return new SystemOptions((float) $out->f_tol, (float) $out->x_tol, (int) $out->max_evals);
    }

    /**
     * Solve F(x) = 0 for n equations in n unknowns, with a difference Jacobian. $f takes the array of
     * n unknowns and returns the array of n residuals. If it throws, the solve stops and the same
     * exception reaches the caller. A result of the wrong length refuses the point (InvalidInput).
     * $x0 holds 1 to 50 numbers; any other length is InvalidInput.
     *
     * @param callable(list<float>): list<float> $f
     * @param list<float|int> $x0
     */
    public static function solveSystem(callable $f, array $x0, ?SystemOptions $options = null): SystemRoot
    {
        return self::system('', $f, null, $x0, $options);
    }

    /**
     * Float form of solveSystem.
     *
     * @param callable(list<float>): list<float> $f
     * @param list<float|int> $x0
     */
    public static function solveSystemF32(callable $f, array $x0, ?SystemOptions $options = null): SystemRoot
    {
        return self::system('_f32', $f, null, $x0, $options);
    }

    /**
     * Solve F(x) = 0 with the Jacobian of the caller. $jac returns the row-major n by n matrix as a
     * flat array: element i * n + j is the derivative of equation i by unknown j.
     *
     * @param callable(list<float>): list<float> $f
     * @param callable(list<float>): list<float> $jac
     * @param list<float|int> $x0
     */
    public static function solveSystemWithJacobian(
        callable $f,
        callable $jac,
        array $x0,
        ?SystemOptions $options = null,
    ): SystemRoot {
        return self::system('', $f, $jac, $x0, $options);
    }

    /**
     * Float form of solveSystemWithJacobian.
     *
     * @param callable(list<float>): list<float> $f
     * @param callable(list<float>): list<float> $jac
     * @param list<float|int> $x0
     */
    public static function solveSystemWithJacobianF32(
        callable $f,
        callable $jac,
        array $x0,
        ?SystemOptions $options = null,
    ): SystemRoot {
        return self::system('_f32', $f, $jac, $x0, $options);
    }

    /** @param list<float|int>|null $values */
    private static function numbers(?array $values, string $what): ?array
    {
        if ($values === null) {
            return null;
        }
        $r = [];
        foreach ($values as $v) {
            if (!is_int($v) && !is_float($v)) {
                throw new RootsException(ErrorKind::InvalidInput, reason: $what . ' must hold numbers');
            }
            $r[] = (float) $v;
        }
        return $r;
    }

    /** A C array of the values (at least one element) and a pointer to it for an option field. */
    private static function carray(\FFI $ffi, string $type, array $values): \FFI\CData
    {
        $a = $ffi->new($type . '[' . max(1, count($values)) . ']');
        foreach ($values as $i => $v) {
            $a[$i] = $v;
        }
        return $a;
    }

    /**
     * Wrap the user functions as C callbacks. An exception is kept, the callback refuses the point
     * so that the C library stops the solve, and the caller throws the exception again afterwards.
     *
     * @return array{0: \Closure, 1: \Closure, 2: \stdClass}
     */
    private static function systemCallbacks(int $n, callable $f, ?callable $jac): array
    {
        $state = new \stdClass();
        $state->error = null;
        $make = static function (?callable $fn, int $want) use ($n, $state): \Closure {
            return static function ($x, $out, $ctx) use ($fn, $want, $n, $state): int {
                if ($state->error !== null || $fn === null) {
                    return 0;
                }
                try {
                    $xs = [];
                    for ($i = 0; $i < $n; $i++) {
                        $xs[] = (float) $x[$i];
                    }
                    $r = $fn($xs);
                    if (!is_array($r)) {
                        throw new \TypeError('the function must return an array');
                    }
                    if (count($r) !== $want) {
                        return 0;
                    }
                    $i = 0;
                    foreach ($r as $v) {
                        if (!is_int($v) && !is_float($v)) {
                            throw new \TypeError('the function must return numbers');
                        }
                        $out[$i++] = (float) $v;
                    }
                    return 1;
                } catch (\Throwable $e) {
                    $state->error = $e;
                    return 0;
                }
            };
        };
        return [$make($f, $n), $make($jac, $n * $n), $state];
    }

    /**
     * @param list<float|int> $x0
     */
    private static function system(string $q, callable $f, ?callable $jac, array $x0, ?SystemOptions $options): SystemRoot
    {
        $ffi = self::ffi();
        $t = $q === '' ? 'double' : 'float';
        $options ??= self::systemDefaults($q);
        $x0 = self::numbers($x0, 'x0');
        $n = count($x0);
        $scale = self::numbers($options->scale, 'scale');
        $step = self::numbers($options->step, 'step');
        foreach (['scale' => $scale, 'step' => $step] as $what => $v) {
            if ($v !== null && count($v) !== $n) {
                throw new RootsException(ErrorKind::InvalidInput, reason: $what . ' must hold n values');
            }
        }
        // The binding makes the work array, with the length that the C function gives.
        $workLen = self::systemWorkLen($n);
        $x = self::carray($ffi, $t, $x0);
        $fx = self::carray($ffi, $t, array_fill(0, max(1, $n), 0.0));
        $work = self::carray($ffi, $t, array_fill(0, max(1, $workLen), 0.0));
        $scaleC = $scale === null ? null : self::carray($ffi, $t, $scale);
        $stepC = $step === null ? null : self::carray($ffi, $t, $step);
        $o = $ffi->new("rm_roots_system_options{$q}");
        $o->f_tol = $options->fTol;
        $o->x_tol = $options->xTol;
        $o->max_evals = self::count($options->maxEvals, 'maxEvals');
        $o->scale = $scaleC === null ? null : $ffi->cast("const {$t} *", $scaleC);
        $o->step = $stepC === null ? null : $ffi->cast("const {$t} *", $stepC);
        $out = $ffi->new("rm_roots_system_result{$q}");
        $detail = $ffi->new("rm_roots_error{$q}");
        [$cf, $cj, $state] = self::systemCallbacks($n, $f, $jac);
        $tail = [$ctx = null, $n, $x, $fx, \FFI::addr($o), $work, $workLen, \FFI::addr($out), \FFI::addr($detail)];
        $status = $jac === null
            ? $ffi->{"rm_roots_solve_system{$q}"}($cf, ...$tail)
            : $ffi->{"rm_roots_solve_system_with_jacobian{$q}"}($cf, $cj, ...$tail);
        if ($state->error !== null) {
            throw $state->error;
        }
        if ($status !== 0) {
            throw self::failure($detail, $status);
        }
        $rx = [];
        $rf = [];
        for ($i = 0; $i < $n; $i++) {
            $rx[] = (float) $x[$i];
            $rf[] = (float) $fx[$i];
        }
        return new SystemRoot(
            $rx,
            $rf,
            SystemStop::from((int) $out->stop),
            (float) $out->residual,
            (float) $out->condition,
            (int) $out->iterations,
            (int) $out->evaluations,
            (int) $out->jacobian_evaluations,
        );
    }

    private static function count(int $n, string $what): int
    {
        if ($n < 0 || $n > self::MAX_UINT32) {
            throw new RootsException(ErrorKind::InvalidInput, reason: $what . ' is out of range');
        }
        return $n;
    }

    /**
     * Wrap the user function as a C callback. An exception is kept, the callback gives NaN so
     * that the C library stops the solve, and the caller throws the exception again afterwards.
     *
     * @return array{0: \Closure, 1: \stdClass}
     */
    private static function callback(int $order, callable $f): array
    {
        $state = new \stdClass();
        $state->error = null;
        if ($order === 0) {
            $cb = static function (float $x, $ctx) use ($f, $state): float {
                if ($state->error !== null) {
                    return NAN;
                }
                try {
                    $v = $f($x);
                    if (!is_int($v) && !is_float($v)) {
                        throw new \TypeError('the function must return a number');
                    }
                    return (float) $v;
                } catch (\Throwable $e) {
                    $state->error = $e;
                    return NAN;
                }
            };
            return [$cb, $state];
        }
        $cb = static function (float $x, $ctx, $value, $d1, $d2 = null) use ($f, $state, $order): void {
            $value[0] = NAN;
            if ($state->error !== null) {
                return;
            }
            try {
                $r = $f($x);
                if (!$r instanceof Derivatives) {
                    throw new \TypeError('the function must return a ' . Derivatives::class);
                }
                $value[0] = $r->value;
                $d1[0] = $r->d1;
                if ($order === 2 && $d2 !== null) {
                    $d2[0] = $r->d2;
                }
            } catch (\Throwable $e) {
                $state->error = $e;
            }
        };
        return [$cb, $state];
    }

    private static function failure(\FFI\CData $d, int $status): RootsException
    {
        $reason = \FFI::string($d->reason);
        return new RootsException(
            ErrorKind::fromStatus($status),
            (float) $d->x,
            (float) $d->value,
            (float) $d->lo,
            (float) $d->hi,
            (float) $d->f_lo,
            (float) $d->f_hi,
            $reason,
        );
    }

    private static function solve(
        string $name,
        string $q,
        int $order,
        callable $f,
        float $a,
        float $b,
        ?float $x0,
        ?Options $options,
    ): Result {
        $ffi = self::ffi();
        $options ??= $q === '' ? self::optionsDefault() : self::optionsDefaultF32();
        $o = $ffi->new("rm_roots_options{$q}");
        $o->xtol = $options->xtol;
        $o->rtol = $options->rtol;
        $o->max_iter = self::count($options->maxIter, 'maxIter');
        $out = $ffi->new("rm_roots_result{$q}");
        $detail = $ffi->new("rm_roots_error{$q}");
        [$cb, $state] = self::callback($order, $f);
        $fn = "rm_roots_{$name}_detail{$q}";
        $status = $x0 === null
            ? $ffi->$fn($cb, null, $a, $b, \FFI::addr($o), \FFI::addr($out), \FFI::addr($detail))
            : $ffi->$fn($cb, null, $a, $b, $x0, \FFI::addr($o), \FFI::addr($out), \FFI::addr($detail));
        if ($state->error !== null) {
            throw $state->error;
        }
        if ($status !== 0) {
            throw self::failure($detail, $status);
        }
        return new Result(
            (float) $out->root,
            (float) $out->value,
            (float) $out->lo,
            (float) $out->hi,
            (int) $out->iterations,
            (int) $out->evaluations,
            Stop::from((int) $out->stop),
        );
    }

    private static function expand(string $q, callable $f, float $a, float $b, float $factor, int $maxSteps): Bracket
    {
        $ffi = self::ffi();
        $out = $ffi->new("rm_roots_bracket{$q}");
        $detail = $ffi->new("rm_roots_error{$q}");
        [$cb, $state] = self::callback(0, $f);
        $fn = "rm_roots_expand_bracket_detail{$q}";
        $status = $ffi->$fn(
            $cb,
            null,
            $a,
            $b,
            $factor,
            self::count($maxSteps, 'maxSteps'),
            \FFI::addr($out),
            \FFI::addr($detail),
        );
        if ($state->error !== null) {
            throw $state->error;
        }
        if ($status !== 0) {
            throw self::failure($detail, $status);
        }
        return new Bracket(
            (float) $out->lo,
            (float) $out->hi,
            (float) $out->f_lo,
            (float) $out->f_hi,
            (int) $out->evaluations,
        );
    }
}
