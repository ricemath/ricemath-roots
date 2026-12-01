# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the ricemath-roots C library."""

from ._solvers import (
    Bracket as Bracket,
)
from ._solvers import (
    InvalidInputError as InvalidInputError,
)
from ._solvers import (
    IterationLimitError as IterationLimitError,
)
from ._solvers import (
    LibraryNotFoundError as LibraryNotFoundError,
)
from ._solvers import (
    NonFiniteValueError as NonFiniteValueError,
)
from ._solvers import (
    NoSignChangeError as NoSignChangeError,
)
from ._solvers import (
    Options as Options,
)
from ._solvers import (
    Root as Root,
)
from ._solvers import (
    RootsError as RootsError,
)
from ._solvers import (
    Stop as Stop,
)
from ._solvers import (
    __version__ as __version__,
)
from ._solvers import (
    bisect as bisect,
)
from ._solvers import (
    bisect_f32 as bisect_f32,
)
from ._solvers import (
    brent as brent,
)
from ._solvers import (
    brent_f32 as brent_f32,
)
from ._solvers import (
    chandrupatla as chandrupatla,
)
from ._solvers import (
    chandrupatla_f32 as chandrupatla_f32,
)
from ._solvers import (
    default_options as default_options,
)
from ._solvers import (
    default_options_f32 as default_options_f32,
)
from ._solvers import (
    expand_bracket as expand_bracket,
)
from ._solvers import (
    expand_bracket_f32 as expand_bracket_f32,
)
from ._solvers import (
    halley as halley,
)
from ._solvers import (
    halley_f32 as halley_f32,
)
from ._solvers import (
    itp as itp,
)
from ._solvers import (
    itp_f32 as itp_f32,
)
from ._solvers import (
    newton as newton,
)
from ._solvers import (
    newton_f32 as newton_f32,
)
from ._solvers import (
    ridders as ridders,
)
from ._solvers import (
    ridders_f32 as ridders_f32,
)
from ._solvers import (
    toms748 as toms748,
)
from ._solvers import (
    toms748_f32 as toms748_f32,
)

__all__ = [
    "Bracket",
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
    "brent",
    "brent_f32",
    "chandrupatla",
    "chandrupatla_f32",
    "default_options",
    "default_options_f32",
    "expand_bracket",
    "expand_bracket_f32",
    "halley",
    "halley_f32",
    "itp",
    "itp_f32",
    "newton",
    "newton_f32",
    "ridders",
    "ridders_f32",
    "toms748",
    "toms748_f32",
]
