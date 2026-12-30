<?php

declare(strict_types=1);

namespace RiceMath\Roots;

/** The kind of a failure. The numbers are the status codes of the C library. */
enum ErrorKind: int
{
    /** The library could not be loaded (no C status). */
    case Library = -1;
    case NoSignChange = 1;
    case NonFiniteValue = 2;
    case InvalidInput = 3;
    case IterationLimit = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;

    /** Map a C status code to a kind; an unknown code gives UnknownError. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status) ?? self::UnknownError;
    }
}
