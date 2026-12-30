<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** An interval with a sign change, the function values at its ends and the number of calls. */
final readonly class Bracket
{
    public function __construct(
        public float $lo,
        public float $hi,
        public float $fLo,
        public float $fHi,
        public int $evaluations,
    ) {
    }
}
