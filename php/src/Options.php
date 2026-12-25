<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** Settings of a solver: absolute tolerance (unit of x), relative tolerance, iteration limit. */
final readonly class Options
{
    public function __construct(
        public float $xtol,
        public float $rtol,
        public int $maxIter,
    ) {
    }
}
