# Copyright (c) 2026 Kevin J. Rice
"""Python exceptions carrying C status and error details."""

from ._native import LIB


class RootsError(Exception):
    """A solver failure, with its native status name and detail fields."""

    def __init__(self, status: int, **fields: float | str) -> None:
        """Initialize the status and the fields specific to this failure."""
        self.status: int = status
        self.status_name: str = LIB.rm_roots_status_name(status).decode()
        self.__dict__.update(fields)
        super().__init__(self.status_name, fields)


class NoSignChangeError(RootsError):
    """The endpoint values have the same sign."""

    lo: float
    hi: float
    f_lo: float
    f_hi: float


class NonFiniteValueError(RootsError):
    """The callback returned a nonfinite value at x."""

    x: float
    value: float


class InvalidInputError(RootsError):
    """The options or bracket are invalid."""

    reason: str


class IterationLimitError(RootsError):
    """The iteration budget expired; the partial bracket remains available."""

    best: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
