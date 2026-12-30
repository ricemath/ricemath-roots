<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** The one exception of the package. It names the kind and carries the error data of the C library. */
final class RootsException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly float $x = NAN,
        public readonly float $value = NAN,
        public readonly float $lo = NAN,
        public readonly float $hi = NAN,
        public readonly float $fLo = NAN,
        public readonly float $fHi = NAN,
        public readonly string $reason = '',
    ) {
        parent::__construct(sprintf(
            '%s: x=%s value=%s lo=%s hi=%s fLo=%s fHi=%s reason="%s"',
            $kind->name,
            self::num($x),
            self::num($value),
            self::num($lo),
            self::num($hi),
            self::num($fLo),
            self::num($fHi),
            $reason,
        ), $kind->value);
    }

    private static function num(float $v): string
    {
        return is_nan($v) ? 'NaN' : (string) $v;
    }
}
