# Copyright (c) 2026 Kevin J. Rice
"""Write docs/wasm-number-forms.tsv: the number forms of the JavaScript package.

The source is docs/number-forms.tsv.

usage, always with `python3 -I tools/gen_wasm_number_forms.py`:
  --write   write docs/wasm-number-forms.tsv
  --check   compare the file with docs/number-forms.tsv and wasm/js/roots.d.ts

The JavaScript package keeps its present names. The `f32` form of a scalar solver is the same
method on the object `roots.f32` (for example `roots.f32.bisect`), which rounds each argument and
each result of the callback to single precision. No function of the list has a `ratio` or an
`integer` form, so the package has no `Ratio` function, no `{ num, den }` type and no bigint
range check for them. When a row of the list gets such a form, `--check` fails until the package
has it. A function with an f32 form in the C library and none here is named with its reason.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from number_forms_common import ROOT, read_list, run

TYPES = ROOT / "wasm/js/roots.d.ts"
OUTPUT = ROOT / "docs/wasm-number-forms.tsv"
COLUMNS = ["function", "js_name", "f32", "ratio", "integer", "reason"]

# Scalar solvers: the method name of `roots.f64` and `roots.f32`.
SOLVERS = {
    "bisect": "bisect",
    "brent": "brent",
    "toms748": "toms748",
    "chandrupatla": "chandrupatla",
    "itp": "itp",
    "ridders": "ridders",
    "newton": "newton",
    "halley": "halley",
    "expand_bracket": "expandBracket",
}
# Functions that the package has on `roots` itself, with no f32 export in the module yet.
NO_F32 = {
    "quadratic_roots": "quadraticRoots",
    "cubic_roots": "cubicRoots",
    "polynomial_roots": "polynomialRoots",
    "polynomial_root_errors": "polynomialRootErrors",
}
NO_F32_REASON = (
    "the module exports only the f64 form; "
    "the f32 form is in the C library, not in this package yet"
)


def solver_methods() -> set[str]:
    """Return the method names of the interface `Solvers` in roots.d.ts."""
    text = TYPES.read_text(encoding="utf-8")
    body = re.search(r"export interface Solvers \{(.*?)\n\}", text, re.DOTALL)
    return set(re.findall(r"^\s+(\w+)\(", body.group(1) if body else "", re.MULTILINE))


def build() -> tuple[list[list[str]], list[str]]:
    """Return the lines of the package list and the problems found."""
    methods = solver_methods()
    problems: list[str] = []
    table: list[list[str]] = []
    for row in read_list():
        plain = row["function"]
        wants = {c: row[c] not in ("-", "") for c in ("f32", "ratio", "integer")}
        problems.extend(
            f"{plain}: the list has {column}; this package has no such form"
            for column in ("ratio", "integer")
            if wants[column]
        )
        if plain in SOLVERS:
            name = SOLVERS[plain]
            if name not in methods:
                problems.append(f"{plain}: {name} is not in Solvers of roots.d.ts")
            if not wants["f32"]:
                problems.append(f"{plain}: the package has an f32 form; the list has none")
            table.append([plain, name, f"f32.{name}", "-", "-", row["reason"]])
        elif plain in NO_F32:
            reason = NO_F32_REASON if wants["f32"] else row["reason"]
            table.append([plain, NO_F32[plain], "-", "-", "-", reason])
        elif wants["f32"]:
            table.append([plain, "-", "-", "-", "-", "the package has no function for it"])
        else:
            table.append([plain, "-", "-", "-", "-", row["reason"]])
    return table, problems


def main(argv: list[str]) -> int:
    """Run the tool."""
    return run(argv, (__doc__ or "", "gen_wasm_number_forms.py"), COLUMNS, build, OUTPUT)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
