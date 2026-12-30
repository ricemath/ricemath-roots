# Copyright (c) 2026 Kevin J. Rice
"""Checks of the package page python/README.md."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
PAIR = re.compile(r"```python\n([^`]*)```\n\nThe output is:\n\n```text\n([^`]*)```\n")
FUNCTIONS = (
    "bisect brent toms748 chandrupatla itp ridders newton halley expand_bracket default_options"
)


def test_examples_print_the_output_blocks(
    capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """Every python example (not the import line) runs and prints the text block after it."""
    pairs = PAIR.findall(README)
    assert len(re.findall(r"```python\n", README)) == len(pairs) + 1  # the import line
    for index, (code, expected) in enumerate(pairs):
        program = tmp_path / f"example_{index}.py"
        program.write_text(code, encoding="utf-8")
        runpy.run_path(str(program))
        assert capsys.readouterr().out == expected, code


def test_sections_and_functions() -> None:
    """The sections are in order, and each function has a section with the parts of the form."""
    titles = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert titles == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Build it yourself",
        "Release notes",
        "Help",
    ]
    assert re.findall(r"^### `(\w+)`$", README, re.MULTILINE) == FUNCTIONS.split()
    parts = re.split(r"^### `\w+`$", README, flags=re.MULTILINE)[1:]
    for name, part in zip(FUNCTIONS.split(), parts, strict=True):
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in part, (name, label)


def test_metadata_and_links() -> None:
    """The project links exist, all page links are absolute, no work text is on the page."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert [link for link in links if not link.startswith(("https://", "#"))] == []
    assert not any(w in README.lower() for w in ("factory-progress", "dev-0", "owner", "path/to/"))
