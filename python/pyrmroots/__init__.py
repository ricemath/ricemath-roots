# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the ricemath-roots C library."""

from ._native import LibraryNotFoundError
from ._solvers import (
    Bracket,
    InvalidInputError,
    IterationLimitError,
    NonFiniteValueError,
    NoSignChangeError,
    Options,
    Root,
    RootsError,
    Stop,
    bisect,
    bisect_f32,
    brent,
    brent_f32,
    chandrupatla,
    chandrupatla_f32,
    default_options,
    default_options_f32,
    expand_bracket,
    expand_bracket_f32,
    halley,
    halley_f32,
    itp,
    itp_f32,
    newton,
    newton_f32,
    ridders,
    ridders_f32,
    toms748,
    toms748_f32,
)
from ._solvers import (
    __version__ as __version__,
)

__all__ = ["Bracket", "InvalidInputError", "IterationLimitError", "LibraryNotFoundError"]
__all__ += ["NoSignChangeError", "NonFiniteValueError", "Options", "Root"]
__all__ += ["RootsError", "Stop", "bisect", "bisect_f32"]
__all__ += ["brent", "brent_f32", "chandrupatla", "chandrupatla_f32"]
__all__ += ["default_options", "default_options_f32", "expand_bracket", "expand_bracket_f32"]
__all__ += ["halley", "halley_f32", "itp", "itp_f32"]
__all__ += ["newton", "newton_f32", "ridders", "ridders_f32"]
__all__ += ["toms748", "toms748_f32"]
