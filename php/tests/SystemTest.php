<?php

declare(strict_types=1);

// Given the reference systems that the Java tests use, when they are solved from PHP, then each result agrees
// at the tolerance of the Java test; given an error in the callback or a start point of the wrong length,
// then the same error reaches the caller (or the kind is named) and the process goes on.
require __DIR__ . '/bootstrap.php';

use RiceMath\Roots\ErrorKind;
use RiceMath\Roots\Roots;
use RiceMath\Roots\RootsException;
use RiceMath\Roots\SystemStop;

/** The numbers of one column of the shared reference file. @return list<float> */
function column(string $name, int $col): array
{
    $file = file(__DIR__ . '/../../tests/systems_data/systems.tsv', FILE_IGNORE_NEW_LINES);
    foreach ($file as $line) {
        $c = explode("\t", $line);
        if ($c[0] === $name) {
            return array_map('floatval', array_values(array_filter(explode(';', $c[$col]), static fn ($s) => $s !== '')));
        }
    }
    check(false, "reference $name is missing");
}

function close(array $a, array $b, float $tol): bool
{
    if (count($a) !== count($b)) {
        return false;
    }
    foreach ($a as $i => $v) {
        if (abs($v - $b[$i]) >= $tol) {
            return false;
        }
    }
    return true;
}

$o = Roots::systemOptionsDefault();
check($o->maxEvals > 0 && $o->fTol > 0 && $o->scale === null, 'default options');
check(Roots::systemOptionsDefaultF32()->fTol > $o->fTol, 'default options f32');
check(Roots::systemWorkLen(2) === 30 && Roots::systemWorkLen(0) === 0 && Roots::systemWorkLen(51) === 0, 'work length');

$start = column('rosenbrock', 2);
$root = column('rosenbrock', 4);
$f = static fn (array $x): array => [10 * ($x[1] - $x[0] * $x[0]), 1 - $x[0]];
$jac = static fn (array $x): array => [-20 * $x[0], 10.0, -1.0, 0.0];
$plain = Roots::solveSystem($f, $start, $o);
$with = Roots::solveSystemWithJacobian($f, $jac, $start, $o);
check(close($plain->x, $root, 1e-9) && $plain->stop instanceof SystemStop, 'rosenbrock');
check(close($with->x, $root, 1e-9) && $with->jacobianEvaluations > 0 && $plain->jacobianEvaluations >= 0, 'rosenbrock jacobian');

$c64 = column('circle_hyperbola', 4);
$s0 = column('circle_hyperbola', 2);
$g = static fn (array $x): array => [$x[0] * $x[0] + $x[1] * $x[1] - 4.0, $x[0] * $x[1] - 1.0];
$gj = static fn (array $x): array => [2 * $x[0], 2 * $x[1], $x[1], $x[0]];
$r32 = Roots::solveSystemF32($g, $s0, Roots::systemOptionsDefaultF32());
check(close($r32->x, $c64, 1e-3), 'circle f32');
$j32 = Roots::solveSystemWithJacobianF32($g, $gj, $s0, Roots::systemOptionsDefaultF32());
check(close($j32->x, $c64, 1e-3), 'circle f32 jacobian');
$d = Roots::solveSystem($g, $s0);
check(close($d->x, $c64, 1e-9) && close($d->f, [0.0, 0.0], 1e-8), 'circle double with default options');

// Scale and step go through to the C library.
$sc = Roots::solveSystem($g, $s0, new RiceMath\Roots\SystemOptions($o->fTol, $o->xTol, $o->maxEvals, [1.0, 1.0], [1e-7, 1e-7]));
check(close($sc->x, $c64, 1e-8), 'scale and step');

// A refusal of the point (false is not possible in PHP: the wrong length of the result refuses it).
try {
    Roots::solveSystem(static fn (array $x): array => [0.0], [1.0, 1.0], $o);
    check(false, 'refusal must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'refusal kind');
}
// A start point with a wrong length: the error names the kind.
foreach ([[], array_fill(0, 51, 1.0)] as $bad) {
    try {
        Roots::solveSystem($f, $bad, $o);
        check(false, 'wrong n must throw');
    } catch (RootsException $e) {
        check($e->kind === ErrorKind::InvalidInput, 'wrong n kind');
        check(str_contains($e->getMessage(), 'InvalidInput'), 'wrong n message names the kind');
    }
}
try {
    Roots::solveSystem($f, [1.0, 1.0], new RiceMath\Roots\SystemOptions($o->fTol, $o->xTol, $o->maxEvals, [1.0]));
    check(false, 'scale of the wrong length must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'scale kind');
}

// An exception in the callback stops the solve and reaches the caller; the process goes on.
$calls = 0;
try {
    Roots::solveSystem(static function (array $x) use (&$calls): array {
        $calls++;
        throw new ArithmeticError('callback');
    }, [1.0, 1.0], $o);
    check(false, 'exception must pass');
} catch (ArithmeticError $e) {
    check($e->getMessage() === 'callback' && $calls === 1, 'exception kept, one call');
}
try {
    Roots::solveSystemWithJacobian($f, static function (array $x): array {
        throw new LogicException('jacobian');
    }, $start, $o);
    check(false, 'jacobian exception must pass');
} catch (LogicException $e) {
    check($e->getMessage() === 'jacobian', 'jacobian exception kept');
}
check(close(Roots::solveSystem($f, $start, $o)->x, $root, 1e-9), 'a solve after an error');

echo "PHP systems: reference file replayed, invalid input and callback exception tested\n";
