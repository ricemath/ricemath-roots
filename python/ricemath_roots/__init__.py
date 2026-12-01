# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the ricemath-roots C library."""

from ._errors import (
    InvalidInputError,
    IterationLimitError,
    NonFiniteValueError,
    NoSignChangeError,
    RootsError,
)
from ._native import LIB, LibraryNotFoundError
from ._solvers import Options, Root, Stop, bisect, bisect_f32, default_options, default_options_f32

__all__ = [
    "InvalidInputError",
    "IterationLimitError",
    "LibraryNotFoundError",
    "NoSignChangeError",
    "NonFiniteValueError",
    "Options",
    "Root",
    "RootsError",
    "Stop",
    "bisect",
    "bisect_f32",
    "default_options",
    "default_options_f32",
]
__version__ = LIB.rm_roots_version().decode()
