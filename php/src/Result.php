<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** Result of a solver: the root, the function value there, the final interval and the counts. */
final readonly class Result
{
    public function __construct(
        public float $root,
        public float $value,
        public float $lo,
        public float $hi,
        public int $iterations,
        public int $evaluations,
        public Stop $stop,
    ) {
    }
}
