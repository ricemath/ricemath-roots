# Copyright (c) 2026 Kevin J. Rice
"""The `Stop` enum, defined once and used by the ctypes layer and the compiled module."""

from enum import IntEnum


class Stop(IntEnum):
    """Why a solver stopped."""

    NONE = 0
    EXACT_ZERO = 1
    TOLERANCE = 2
    NO_PROGRESS = 3
