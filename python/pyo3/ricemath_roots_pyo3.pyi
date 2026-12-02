# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable
from enum import Enum

__version__: str
__all__: list[str]

class RootsError(Exception):
    status: int
    status_name: str

class NoSignChangeError(RootsError):
    lo: float
    hi: float
    f_lo: float
    f_hi: float

class NonFiniteValueError(RootsError):
    x: float
    value: float

class InvalidInputError(RootsError):
    reason: str

class IterationLimitError(RootsError):
    best: float
    lo: float
    hi: float
    iterations: int
    evaluations: int

class Stop(Enum):
    NONE = 0
    EXACT_ZERO = 1
    TOLERANCE = 2
    NO_PROGRESS = 3

class Options:
    xtol: float
    rtol: float
    max_iter: int
    def __init__(self, xtol: float, rtol: float, max_iter: int) -> None: ...

class Root:
    root: float
    value: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
    stop: Stop
    def __init__(
        self,
        root: float,
        value: float,
        lo: float,
        hi: float,
        iterations: int,
        evaluations: int,
        stop: Stop,
    ) -> None: ...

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
