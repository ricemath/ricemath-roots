# Copyright (c) 2026 Kevin J. Rice
"""Checks of the package page: python/README.md and its metadata in python/pyproject.toml."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
PROJECT = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]


PAIR = re.compile(r"```python\n([^`]*)```\n\nThe output is:\n\n```text\n([^`]*)```\n")


def test_examples_print_the_output_blocks(
    capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """Every python example (not the import line) runs and prints the text block after it."""
    pairs = PAIR.findall(README)
    assert len(pairs) == 13
    blocks = re.findall(r"```python\n(.*?)```", README, re.DOTALL)
    assert len(blocks) == len(pairs) + 1  # the import line has no output
    for index, (code, expected) in enumerate(pairs):
        program = tmp_path / f"readme_example_{index}.py"
        program.write_text(code, encoding="utf-8")
        runpy.run_path(str(program))
        assert capsys.readouterr().out == expected, code


def test_sections() -> None:
    """The title and the sections are present, in order."""
    assert README.splitlines()[0] == "# pyrmathroots"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathroots" in README


def test_each_function_has_a_section() -> None:
    """Each public function has a section with the parts of the form."""
    names = ["bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"]
    names += ["expand_bracket", "default_options"]
    headers = re.findall(r"^### `(\w+)`$", README, re.MULTILINE)
    assert headers == names
    parts = re.split(r"^### `\w+`$", README, flags=re.MULTILINE)[1:]
    for name, part in zip(names, parts, strict=True):
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in part, (name, label)
        assert f"[`{name}`](#{name})" in README


def test_metadata() -> None:
    """The readme is the file, and the project links are present."""
    assert PROJECT["readme"] == "README.md"
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(PROJECT["urls"])


def test_links_are_absolute() -> None:
    """PyPI does not resolve relative links."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert [link for link in links if not link.startswith(("https://", "#"))] == []


@pytest.mark.parametrize("text", ["factory-progress", "dev-0", "owner", "path/to/"])
def test_no_repository_work_text(text: str) -> None:
    """The package page holds no text about the work on the repository."""
    assert text not in README.lower()
