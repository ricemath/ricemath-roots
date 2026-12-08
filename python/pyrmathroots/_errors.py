# Copyright (c) 2026 Kevin J. Rice
"""Errors of the package that do not need the C library or the compiled module."""


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""
