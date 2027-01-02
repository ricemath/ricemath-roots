# Copyright (c) 2026 Kevin J. Rice
"""Given the package, its assistant.json equals the description file of the repository."""

import json
from importlib.resources import files
from pathlib import Path

import pyrmathroots as r

DATA = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_has_assistant_json_equal_to_docs() -> None:
    """Given the package, when assistant.json is opened, then it equals the docs copy."""
    text = files("pyrmathroots").joinpath("assistant.json").read_text(encoding="utf-8")
    assert text == DATA.read_text(encoding="utf-8")
    assert json.loads(text)["library"] == "pyrmathroots"


def test_every_entry_is_a_function_of_the_package() -> None:
    """Given the entries, when the names are looked up, then the package has each function."""
    for entry in json.loads(DATA.read_text(encoding="utf-8"))["functions"]:
        assert callable(getattr(r, entry["function"]))
