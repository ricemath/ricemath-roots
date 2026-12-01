# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from typing import TypeAlias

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

class LibraryNotFoundError(OSError): ...

class RootsError(Exception):
    status: int
    status_name: str
    def __init__(self, status: int, **fields: float | str) -> None: ...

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

class Stop(IntEnum):
    NONE = 0
    EXACT_ZERO = 1
    TOLERANCE = 2
    NO_PROGRESS = 3

@dataclass(frozen=True)
class Options:
    xtol: float
    rtol: float
    max_iter: int

@dataclass(frozen=True)
class Root:
    root: float
    value: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
    stop: Stop

__version__: str

def default_options() -> Options: ...
def default_options_f32() -> Options: ...
def bisect(
    f: Function,
    a: float,
    b: float,
    options: Options | None = None,
) -> Root: ...
def bisect_f32(
    f: Function,
    a: float,
    b: float,
    options: Options | None = None,
) -> Root: ...
