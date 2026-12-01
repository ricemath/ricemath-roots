# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable
from typing import TypeAlias

from ._errors import InvalidInputError as InvalidInputError
from ._errors import IterationLimitError as IterationLimitError
from ._errors import NonFiniteValueError as NonFiniteValueError
from ._errors import NoSignChangeError as NoSignChangeError
from ._errors import RootsError as RootsError
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._solvers import Options as Options
from ._solvers import Root as Root
from ._solvers import Stop as Stop

Function: TypeAlias = Callable[[float], float]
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
__version__: str

def default_options() -> Options: ...
def default_options_f32() -> Options: ...
def bisect(f: Function, a: float, b: float, options: Options | None = None) -> Root: ...
def bisect_f32(f: Function, a: float, b: float, options: Options | None = None) -> Root: ...
