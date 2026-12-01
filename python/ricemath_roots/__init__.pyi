# Copyright Kevin J. Rice
"""Public signatures for the ctypes package."""

from collections.abc import Callable

from ._errors import (
    InvalidInputError as InvalidInputError,
)
from ._errors import (
    IterationLimitError as IterationLimitError,
)
from ._errors import (
    NonFiniteValueError as NonFiniteValueError,
)
from ._errors import (
    NoSignChangeError as NoSignChangeError,
)
from ._errors import (
    RootsError as RootsError,
)
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._solvers import Options as Options
from ._solvers import Root as Root
from ._solvers import Stop as Stop

__version__: str
__all__: list[str]

def default_options() -> Options: ...
def default_options_f32() -> Options: ...
def bisect(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Root: ...
def bisect_f32(
    f: Callable[[float], float],
    a: float,
    b: float,
    options: Options | None = None,
) -> Root: ...
