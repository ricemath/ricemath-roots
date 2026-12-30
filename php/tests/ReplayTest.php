<?php

declare(strict_types=1);

// Given the fixtures of the repository, when they are replayed through the PHP package with the
// callbacks of the C test catalog, then each result agrees at the tolerance of the other bindings.
require __DIR__ . '/bootstrap.php';

use RiceMath\Roots\Derivatives;
use RiceMath\Roots\Result;
use RiceMath\Roots\Roots;
use RiceMath\Roots\RootsException;
use RiceMath\Roots\Stop;

$lib = getenv('RICEMATH_ROOTS_LIB');
check(is_string($lib) && $lib !== '', 'RICEMATH_ROOTS_LIB must name a library built with the catalog feature');
$catalog = FFI::cdef(
    'void rm_roots_catalog_fd2(double x, void *ctx, double *value, double *d1, double *d2);',
    $lib,
);
$ctx = $catalog->new('uint32_t');
$vv = $catalog->new('double');
$vd = $catalog->new('double');
$vdd = $catalog->new('double');
$pc = FFI::addr($ctx);
$pv = FFI::addr($vv);
$pd = FFI::addr($vd);
$pdd = FFI::addr($vdd);

/** @return array{0: float, 1: float, 2: float} value, d1, d2 of catalog problem $index at $x */
function evaluate(int $index, float $x): array
{
    global $catalog, $ctx, $vv, $vd, $vdd, $pc, $pv, $pd, $pdd;
    $ctx->cdata = $index;
    $catalog->rm_roots_catalog_fd2($x, $pc, $pv, $pd, $pdd);
    return [$vv->cdata, $vd->cdata, $vdd->cdata];
}

function f32(float $x): float
{
    return unpack('g', pack('g', $x))[1];
}

function bitsOf(float $x, bool $single): string
{
    return bin2hex(pack($single ? 'G' : 'E', $x));
}

function fromBits(string $hex, bool $single): float
{
    return unpack($single ? 'G' : 'E', (string) hex2bin($hex))[1];
}

/** Distance from |x| to the next larger number of the format. */
function ulp(float $x, bool $single): float
{
    $x = abs($x);
    $step = static function (float $v) use ($single): float {
        $bits = unpack($single ? 'N' : 'J', pack($single ? 'G' : 'E', $v))[1];
        return unpack($single ? 'G' : 'E', pack($single ? 'N' : 'J', $bits + 1))[1];
    };
    return $step($x) - $x;
}

function sign(float $x): int
{
    return bin2hex(pack('E', $x))[0] >= '8' ? -1 : 1;
}

function solve(string $method, int $index, array $row, bool $single): Result
{
    $derivative = $method === 'newton' || $method === 'halley';
    $a = (float) $row[3];
    $b = (float) $row[4];
    $x0 = $row[5] === '-' ? 0.0 : (float) $row[5];
    $r = static fn (float $v): float => $single ? f32($v) : $v;
    if ($derivative) {
        $f = static function (float $x) use ($index, $r): Derivatives {
            [$v, $d1, $d2] = evaluate($index, $x);
            return new Derivatives($r($v), $r($d1), $r($d2));
        };
    } else {
        $f = static fn (float $x): float => $r(evaluate($index, $x)[0]);
    }
    $name = $method . ($single ? 'F32' : '');
    try {
        return $derivative ? Roots::$name($f, $a, $b, $x0) : Roots::$name($f, $a, $b);
    } catch (RootsException $e) {
        check(false, $row[0] . " $name: " . $e->getMessage());
    }
}

function verify(Result $r, int $index, array $row, bool $single, string $method): void
{
    $ctxName = $row[0] . " $method " . ($single ? 'f32' : 'f64');
    check(is_finite($r->root) && $r->lo <= $r->root && $r->root <= $r->hi, "$ctxName bracket");
    $expected = evaluate($index, $r->root)[0];
    $expected = $single ? f32($expected) : $expected;
    check(bitsOf($r->value, false) === bitsOf($expected, false), "$ctxName value");
    $width = $r->stop === Stop::ExactZero ? 0.0 : $r->hi - $r->lo;
    if ($r->stop === Stop::ExactZero) {
        check($r->value == 0, "$ctxName exact");
    } else {
        $fLo = evaluate($index, $r->lo)[0];
        $fHi = evaluate($index, $r->hi)[0];
        if ($single) {
            $fLo = f32($fLo);
            $fHi = f32($fHi);
        }
        check($fLo == 0 || $fHi == 0 || sign($fLo) !== sign($fHi), "$ctxName sign");
        if ($r->stop === Stop::Tolerance) {
            $o = $single ? Roots::optionsDefaultF32() : Roots::optionsDefault();
            $x = $single ? f32($r->root) : $r->root;
            check($width <= $o->xtol + $o->rtol * abs($x), "$ctxName tolerance");
        } else {
            $next = $r->lo + ulp($r->lo, $single) * ($r->lo >= 0 ? 1 : -1);
            check($r->hi == $r->lo || $r->hi == $next || $r->hi - $r->lo <= 2 * ulp($r->lo, $single), "$ctxName progress");
        }
    }
    $root = (float) $row[6];
    $h = (float) $row[10];
    $slack = 2 * ulp($single ? f32($root) : $root, $single);
    check(abs($r->root - $root) <= $width + $h + $slack, "$ctxName oracle");
    foreach ([8, 9] as $col) {
        if ($row[$col] !== '-') {
            $y = (float) $row[$col];
            check(abs($r->root - $y) <= $width + 2 * $h + 8 * 2.220446049250313e-16 * abs($y) + $slack, "$ctxName reference");
        }
    }
    check($r->iterations <= 100 && $r->evaluations > 0, "$ctxName counts");
}

$results = file($argv[1], FILE_IGNORE_NEW_LINES) ?: [];
$indices = [];
foreach ($results as $line) {
    $f = explode("\t", $line);
    if ($f[0] === 'P') {
        $indices[$f[2]] = (int) $f[1];
    }
}
check(count($indices) === 204, 'catalog size');

$solves = 0;
$rows = 0;
foreach ([false, true] as $single) {
    $lines = file(__DIR__ . '/../../tests/fixtures/' . ($single ? 'problems_f32.tsv' : 'problems.tsv'), FILE_IGNORE_NEW_LINES) ?: [];
    foreach ($lines as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "id\t")) {
            continue;
        }
        $row = explode("\t", $line);
        check(isset($indices[$row[0]]), 'unknown problem ' . $row[0]);
        $index = $indices[$row[0]];
        foreach (['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley'] as $method) {
            if ($method === 'newton' || $method === 'halley') {
                if ($row[5] === '-' || !is_finite(evaluate($index, (float) $row[5])[1])) {
                    continue;
                }
            }
            verify(solve($method, $index, $row, $single), $index, $row, $single, $method);
            $solves++;
        }
        $rows++;
    }
}
check($rows === 397 && $solves > 2400, "replay completeness: $rows rows, $solves solves");

$calls = 0;
foreach ($results as $line) {
    $f = explode("\t", $line);
    if ($f[0] !== 'E') {
        continue;
    }
    $single = $f[1] === 'f32';
    $index = (int) $f[2];
    $status = (int) $f[5];
    $a = fromBits($f[3], $single);
    $b = fromBits($f[4], $single);
    $fn = static fn (float $x): float => $single ? f32(evaluate($index, $x)[0]) : evaluate($index, $x)[0];
    try {
        $r = $single ? Roots::expandBracketF32($fn, $a, $b, 2.0, 60) : Roots::expandBracket($fn, $a, $b, 2.0, 60);
        check($status === 0, "unexpected expansion success $index");
        foreach ([$r->lo, $r->hi, $r->fLo, $r->fHi] as $j => $v) {
            check(bitsOf($v, $single) === $f[6 + $j], "expansion bits $index");
        }
        check($r->evaluations === (int) $f[10], "expansion evaluations $index");
    } catch (RootsException $e) {
        check($e->kind->value === $status, "expansion error $index");
    }
    $calls++;
}
check($calls === 408, "expansion coverage: $calls");
echo "PHP expansion: $calls C-library reference results agree bit for bit\n";
echo "PHP replay: $rows fixture rows, $solves solves; properties and both references agree\n";
