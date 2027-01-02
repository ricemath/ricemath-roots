# Copyright (c) 2026 Kevin J. Rice
"""Write docs/c-number-forms.tsv: the number forms of the C library, from docs/number-forms.tsv.

usage, always with `python3 -I tools/gen_c_number_forms.py`:
  --write   write docs/c-number-forms.tsv
  --check   compare the file with docs/number-forms.tsv and the C header

The list of the forms is docs/number-forms.tsv. A form with `-` there does not exist in the C
library. The form names are the C name of the plain function with the ending `_f32`, `_ratio`
or `_i64`. The C library keeps its present names; only the ending of the form is added. Each
function that the list marks with `native` in the `f32` column has its `_f32` function in the
header. No function of the list has a `ratio` or an `integer` form now, so the C library has no
`_ratio` or `_i64` function and the header has no `rm_ratio` type. When a row of the list gets
such a form, `--check` fails until the header and the C source have it (the C functions are
written in full text, with no macro that joins names).
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FORMS = ROOT / "docs/number-forms.tsv"
HEADER = ROOT / "capi/include/ricemath_roots.h"
OUTPUT = ROOT / "docs/c-number-forms.tsv"
COLUMNS = ["function", "c_name", "f32", "ratio", "i64", "reason"]

# The C name of a function of the list (without `rm_roots_`), or None with the reason.
C_NAMES: dict[str, str | None] = {
    "bisect": "bisect",
    "expand_bracket": "expand_bracket",
    "brent": "brent",
    "chandrupatla": "chandrupatla",
    "itp": "itp",
    "newton": "newton",
    "halley": "halley",
    "quadratic_roots": "quadratic",
    "cubic_roots": "cubic",
    "polynomial_roots": "polynomial",
    "polynomial_root_errors": "polynomial_errors",
    "polynomial_roots_work_len": "polynomial_work_len",
    "ridders": "ridders",
    "toms748": "toms748",
    "root_bound": "root_bound",
    "isolate_real_roots": "isolate_real_roots",
    "refine_real_roots": "refine_real_roots",
    "real_roots": "real_roots",
    "count_real_roots": "count_real_roots",
    "count_real_roots_rational": "count_real_roots_rational",
    "count_real_roots_in": "count_real_roots_in",
    "count_real_roots_in_rational": "count_real_roots_in_rational",
    "count_positive_roots": "count_positive_roots",
    "count_negative_roots": "count_negative_roots",
    "sign_changes": "sign_changes",
    "has_multiple_root": "has_multiple_root",
    "solve_system": "solve_system",
    "solve_system_with_jacobian": "solve_system_with_jacobian",
    "work_len": "system_work_len",
    "bisect_batch": None,
    "chandrupatla_batch": None,
    "batch_kernel": None,
    "attach_derivative": None,
    "square_free_part": None,
    "sturm_sequence": None,
}
NO_C = "the C library has no function for it"


def read_list() -> list[dict[str, str]]:
    """Return the rows of docs/number-forms.tsv."""
    lines = FORMS.read_text(encoding="utf-8").splitlines()
    head = lines[0].split("\t")
    rows = []
    for line in lines[1:]:
        cells = line.split("\t")
        cells += [""] * (len(head) - len(cells))
        rows.append(dict(zip(head, cells, strict=True)))
    return rows


def header_names() -> set[str]:
    """Return the function names that the C header declares."""
    text = HEADER.read_text(encoding="utf-8")
    return set(re.findall(r"\b(rm_roots_\w+)\(", text))


def build() -> tuple[list[list[str]], list[str]]:
    """Return the lines of the C list and the problems found."""
    names = header_names()
    problems: list[str] = []
    table: list[list[str]] = []
    for row in read_list():
        plain = row["function"]
        if plain not in C_NAMES:
            problems.append(f"{plain}: add it to C_NAMES of tools/gen_c_number_forms.py")
            continue
        base = C_NAMES[plain]
        if base is None:
            table.append([plain, "-", "-", "-", "-", NO_C])
            continue
        c_name = f"rm_roots_{base}"
        if c_name not in names:
            problems.append(f"{plain}: {c_name} is not in the header")
            continue
        cells = []
        for column, ending in (("f32", "_f32"), ("ratio", "_ratio"), ("integer", "_i64")):
            want = row[column] not in ("-", "")
            have = c_name + ending in names
            if want and not have:
                problems.append(f"{plain}: the list has {column}, the header lacks {ending}")
            if have and not want and column != "f32":
                problems.append(f"{plain}: the header has {ending}, the list has no {column}")
            cells.append(c_name + ending if have else "-")
        table.append([plain, c_name, *cells, row["reason"]])
    for name in sorted(names):
        known = {t[1] for t in table}
        if re.search(r"_(ratio|i64)$", name) and name.rsplit("_", 1)[0] not in known:
            problems.append(f"{name}: no row of the list")
    return table, problems


def render(table: list[list[str]]) -> str:
    """Return the text of docs/c-number-forms.tsv."""
    out = ["# @generated by tools/gen_c_number_forms.py from docs/number-forms.tsv; do not edit"]
    out.append("\t".join(COLUMNS))
    out.extend("\t".join(cells) for cells in table)
    return "\n".join(out) + "\n"


def main(argv: list[str]) -> int:
    """Run the tool."""
    if len(argv) != 2 or argv[1] not in ("--write", "--check"):
        print(__doc__)
        return 2
    table, problems = build()
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    text = render(table)
    if argv[1] == "--write":
        OUTPUT.write_text(text, encoding="utf-8")
        return 0
    if not OUTPUT.exists() or OUTPUT.read_text(encoding="utf-8") != text:
        print("docs/c-number-forms.tsv is not current: run --write", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
