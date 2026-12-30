<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** Why a system run ended without an error. The numbers are the stop codes of the C library. */
enum SystemStop: int
{
    /** The largest residual is at or below fTol. */
    case Residual = 1;
    /** The step is at or below xTol and the residual is small. */
    case Step = 2;
    /** No progress: a local minimum of the residual, perhaps no root. */
    case NoProgress = 3;
    /** The limit of function calls was reached. */
    case EvaluationLimit = 4;
}
