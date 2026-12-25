<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** Result of a system solver: the root, the residuals there, the stop reason and the counts. */
final readonly class SystemRoot
{
    /**
     * @param list<float> $x the root
     * @param list<float> $f the residuals at the root
     */
    public function __construct(
        public array $x,
        public array $f,
        public SystemStop $stop,
        public float $residual,
        public float $condition,
        public int $iterations,
        public int $evaluations,
        public int $jacobianEvaluations,
    ) {
    }
}
