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


def test_example_prints_the_output_block(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """The first python block runs and prints the text block that follows it."""
    code, rest = README.split("```python\n", 1)[1].split("```\n", 1)
    expected = rest.split("```text\n", 1)[1].split("```\n", 1)[0]
    program = tmp_path / "readme_example.py"
    program.write_text(code, encoding="utf-8")
    runpy.run_path(str(program))
    assert capsys.readouterr().out == expected


def test_sections() -> None:
    """The title and the sections are present, in order."""
    assert README.splitlines()[0] == "# pyrmathroots"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathroots" in README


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
    assert [link for link in links if not link.startswith("https://")] == []


@pytest.mark.parametrize("text", ["factory-progress", "dev-0", "owner", "path/to/"])
def test_no_repository_work_text(text: str) -> None:
    """The package page holds no text about the work on the repository."""
    assert text not in README.lower()
