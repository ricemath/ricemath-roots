# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the ricemath-roots C library."""

from ._solvers import (
    InvalidInputError as InvalidInputError,
    IterationLimitError as IterationLimitError,
    LibraryNotFoundError as LibraryNotFoundError,
    NoSignChangeError as NoSignChangeError,
    NonFiniteValueError as NonFiniteValueError,
    RootsError as RootsError,
    Options as Options,
    Root as Root,
    Stop as Stop,
    Bracket as Bracket,
    default_options as default_options,
    default_options_f32 as default_options_f32,
    bisect as bisect,
    bisect_f32 as bisect_f32,
    brent as brent,
    brent_f32 as brent_f32,
    toms748 as toms748,
    toms748_f32 as toms748_f32,
    chandrupatla as chandrupatla,
    chandrupatla_f32 as chandrupatla_f32,
    itp as itp,
    itp_f32 as itp_f32,
    ridders as ridders,
    ridders_f32 as ridders_f32,
    newton as newton,
    newton_f32 as newton_f32,
    halley as halley,
    halley_f32 as halley_f32,
    expand_bracket as expand_bracket,
    expand_bracket_f32 as expand_bracket_f32,
    __version__ as __version__,
)

__all__ = ['InvalidInputError', 'IterationLimitError', 'LibraryNotFoundError', 'NoSignChangeError', 'NonFiniteValueError', 'RootsError', 'Options', 'Root', 'Stop', 'Bracket', 'default_options', 'default_options_f32', 'bisect', 'bisect_f32', 'brent', 'brent_f32', 'toms748', 'toms748_f32', 'chandrupatla', 'chandrupatla_f32', 'itp', 'itp_f32', 'ridders', 'ridders_f32', 'newton', 'newton_f32', 'halley', 'halley_f32', 'expand_bracket', 'expand_bracket_f32']
