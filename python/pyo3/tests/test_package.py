"""Given the installed wheel, verify signatures and package metadata."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_roots_pyo3 as native

PACKAGE = Path(__file__).resolve().parents[1]


def test_package() -> None:
    """When inspecting public names, then the stub covers them and parameters agree."""
    tree = ast.parse((PACKAGE / "ricemath_roots_pyo3.pyi").read_text(encoding="utf-8"))
    declarations = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in dir(native):
        if name.startswith("_"):
            continue
        assert name in declarations
        node = declarations[name]
        if isinstance(node, ast.ClassDef) and name in {"Options", "Root"}:
            node = next(item for item in node.body if isinstance(item, ast.FunctionDef))
        if isinstance(node, ast.FunctionDef):
            parameters = [arg.arg for arg in node.args.args if arg.arg != "self"]
            assert parameters == list(inspect.signature(getattr(native, name)).parameters)
    cargo = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert native.__version__ == cargo["package"]["version"]
