# Copyright (c) 2026 Kevin J. Rice
"""Coverage of the number forms: docs/number-forms.tsv against the names of the package."""

import csv
import re
from pathlib import Path

import pyrmathroots as p
from pyrmathroots import polynomial

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python" / "README.md").read_text(encoding="utf-8")

# Functions of the list that this package does not have, each with the reason on the page.
ABSENT = {
    "batch_kernel",
    "bisect_batch",
    "chandrupatla_batch",
    "attach_derivative",
    "work_len",
}
POLYNOMIAL = {
    "quadratic_roots",
    "cubic_roots",
    "polynomial_roots",
    "polynomial_root_errors",
}


def rows() -> list[dict[str, str]]:
    """Read the rows of docs/number-forms.tsv."""
    with (ROOT / "docs" / "number-forms.tsv").open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def exported(name: str) -> bool:
    """Tell whether the package (or its polynomial module) exports the name."""
    if name.removesuffix("_f32") in POLYNOMIAL:
        return hasattr(polynomial, name)
    return hasattr(p, name)


def test_each_f32_form_of_the_list_exists() -> None:
    """Given a native f32 form in the list, then the package has NAME_f32 or the page names it."""
    for row in rows():
        name = row["function"]
        if name in ABSENT or row["f32"] != "native":
            continue
        assert exported(name + "_f32"), name
        assert exported(name), name


def test_absent_functions_are_on_the_page() -> None:
    """Given a function of the list with no Python function, then the page names it."""
    section = README.split("## Number types")[1].split("\n## ")[0]
    for name in ABSENT:
        assert name in section or not any(r["function"] == name for r in rows()), name
        assert not exported(name), name


def test_no_ratio_or_integer_form_is_listed() -> None:
    """Given the list, when a row gets a ratio or integer form, then this test fails.

    This language has no such form: the name stays one name for float values.
    """
    for row in rows():
        assert row["ratio"] == "-", row["function"]
        assert row["integer"] == "-", row["function"]
    for name in p.__all__:
        assert not re.search(r"_(ratio|i64)$", name), name


def test_no_function_rounds_an_integer_to_a_ratio() -> None:
    """Given the integer 2^53 + 1, then no function here has a rounded ratio form to refuse it.

    The list has no ratio form, so the check is that the package has none.
    """
    assert all(not hasattr(p, name + "_ratio") for name in p.__all__)
