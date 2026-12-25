<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** What a derivative callback returns: f(x), f'(x) and f''(x) (use 0.0 for d2 with Newton). */
final readonly class Derivatives
{
    public function __construct(
        public float $value,
        public float $d1,
        public float $d2 = 0.0,
    ) {
    }
}
