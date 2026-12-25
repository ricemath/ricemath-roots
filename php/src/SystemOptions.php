<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/**
 * Settings of a system solver: residual tolerance (unit of the residuals), step tolerance (unit of x),
 * limit of function calls. scale and step are null or hold one value above 0 for each unknown.
 */
final readonly class SystemOptions
{
    /**
     * @param ?list<float> $scale
     * @param ?list<float> $step
     */
    public function __construct(
        public float $fTol,
        public float $xTol,
        public int $maxEvals,
        public ?array $scale = null,
        public ?array $step = null,
    ) {
    }
}
