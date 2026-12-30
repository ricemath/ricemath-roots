<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** Why a successful search stopped. */
enum Stop: int
{
    case None = 0;
    case ExactZero = 1;
    case Tolerance = 2;
    case NoProgress = 3;
}
