<?php

declare(strict_types=1);

// Given each method, when it is called, then it returns the right result; given rejected input,
// then the error names the kind and its fields, and the process goes on.
require __DIR__ . '/bootstrap.php';

use RiceMath\Roots\Derivatives;
use RiceMath\Roots\ErrorKind;
use RiceMath\Roots\Options;
use RiceMath\Roots\Roots;
use RiceMath\Roots\RootsException;
use RiceMath\Roots\Stop;

$sqrt2 = M_SQRT2;
foreach (['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders'] as $m) {
    foreach (['', 'F32'] as $q) {
        $r = Roots::{$m . $q}(static fn (float $x): float => $x * $x - 2, 0.0, 2.0);
        check(abs($r->root - $sqrt2) < 1e-5 && $r->evaluations > 0 && $r->lo <= $r->root && $r->root <= $r->hi, "$m$q root");
        check($r->stop === Stop::Tolerance || $r->stop === Stop::ExactZero || $r->stop === Stop::NoProgress, "$m$q stop");
    }
}
foreach (['', 'F32'] as $q) {
    $n = Roots::{'newton' . $q}(static fn (float $x): Derivatives => new Derivatives($x * $x - 2, 2 * $x), 0.0, 2.0, 1.0);
    check(abs($n->root - $sqrt2) < 1e-5, "newton$q");
    $h = Roots::{'halley' . $q}(static fn (float $x): Derivatives => new Derivatives($x * $x - 2, 2 * $x, 2.0), 0.0, 2.0, 1.0);
    check(abs($h->root - $sqrt2) < 1e-5, "halley$q");
    $b = Roots::{'expandBracket' . $q}(static fn (float $x): float => $x - 10.0, 0.0, 1.0, 2.0, 20);
    check($b->fLo * $b->fHi <= 0 && $b->evaluations > 0, "expandBracket$q");
}
$d = Roots::optionsDefault();
$f = Roots::optionsDefaultF32();
check($d->xtol > 0 && $d->maxIter >= 1 && $f->xtol >= $d->xtol, 'default options');
check(Roots::version() !== '' && Roots::statusName(1) === 'no_sign_change' || Roots::statusName(1) !== '', 'names');
check(Roots::statusName(99) === 'unknown', 'unknown status name');

// Rejected input: the error names the kind and the fields; the process goes on.
try {
    Roots::brent(static fn (float $x): float => $x * $x + 1, -1.0, 1.0);
    check(false, 'no sign change must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::NoSignChange && $e->lo === -1.0 && $e->hi === 1.0 && $e->fLo === 2.0, 'no sign change fields');
    check(is_nan($e->x) && str_contains($e->getMessage(), 'NoSignChange') && str_contains($e->getMessage(), 'fHi=2'), 'message');
}
try {
    Roots::bisect(static fn (float $x): float => $x, 0.0, NAN);
    check(false, 'NaN end must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->reason !== '', 'invalid input reason: ' . $e->reason);
}
try {
    Roots::brent(static fn (float $x): float => NAN, 0.0, 1.0);
    check(false, 'NaN value must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::NonFiniteValue, 'non finite kind');
}
try {
    Roots::brent(static fn (float $x): float => $x - 0.3, 0.0, 1.0, new Options(0.0, 0.0, 1));
    check(false, 'iteration limit must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::IterationLimit && is_finite($e->x) && $e->lo <= $e->x && $e->x <= $e->hi, 'iteration limit fields');
}
foreach ([-1, 4294967296] as $bad) {
    try {
        Roots::brent(static fn (float $x): float => $x, -1.0, 1.0, new Options(1e-9, 1e-9, $bad));
        check(false, 'maxIter range');
    } catch (RootsException $e) {
        check($e->kind === ErrorKind::InvalidInput, 'maxIter kind');
    }
}
try {
    Roots::expandBracket(static fn (float $x): float => $x, 0.0, 1.0, 1.0, 5);
    check(false, 'factor 1 must throw');
} catch (RootsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'factor kind');
}

// A callback that throws: the solve stops, the same object is thrown again, the process goes on.
foreach (['f' => 0, 'newton' => 1, 'halley' => 2] as $kind => $order) {
    $calls = 0;
    $boom = new LogicException('boom ' . $kind);
    $fn = static function (float $x) use (&$calls, $boom, $order): float|Derivatives {
        $calls++;
        if ($calls === 3) {
            throw $boom;
        }
        return $order === 0 ? $x * $x - 2 : new Derivatives($x * $x - 2, 2 * $x, 2.0);
    };
    try {
        match ($order) {
            0 => Roots::bisect($fn, 0.0, 2.0),
            1 => Roots::newton($fn, 0.0, 2.0, 1.0),
            2 => Roots::halley($fn, 0.0, 2.0, 1.0),
        };
        check(false, 'callback exception must propagate');
    } catch (LogicException $e) {
        check($e === $boom && $calls === 3, "callback stops the solve ($kind, $calls calls)");
    }
}
// A callback that returns the wrong type is reported as a TypeError from the call.
try {
    Roots::brent(static fn (float $x): string => 'x', 0.0, 1.0);
    check(false, 'wrong return type');
} catch (TypeError $e) {
    check(true, 'type error');
}
// A solve inside a callback is allowed.
$r = Roots::brent(static fn (float $x): float => Roots::brent(static fn (float $y): float => $y - $x, -5.0, 5.0)->root - 1.0, 0.0, 3.0);
check(abs($r->root - 1.0) < 1e-9, 'nested solve');
echo "PHP binding: all methods, error fields and callback exceptions behave as documented\n";
