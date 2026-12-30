# Source register of the public functions

Every public function shows where its method comes from and how it works inside. The statement must be
true, so a gap stays visible until it is closed. The checker is `tools/bibliography.py`; the gate runs
`python3 -I tools/bibliography.py --check`. `--write` makes the generated files.

## The files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked
  and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<anchor>`;
  `refs` = list of `{work, locator, read, via, role}`; `note`; and `of` for a same-as entry.
  - `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`,
    `_into` or typed form of the plain function `of`; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source. A definition section has a line that starts `Definition:`. A derived section
  has a line that starts `Derivation:` with the full derivation from stated starting equations.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names of the gap list at the start. It only gets shorter; the check fails for a
  gap name that is not in it.
- Made by `--write`: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc,
  a `**Sources:**` line in each function section of `docs/pages/functions.md`, and the line of the README
  between `<!-- bibliography:start -->` and `<!-- bibliography:end -->`. Never edit them by hand.

## A complete function

A function is complete when it is: definition or derived, with the definition or a full derivation from
stated starting equations in its section; or another kind with one ref that has a locator and `read`
direct or via (a `see-also` ref does not count); or same-as a complete function. Fitted coefficients
cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`; its function stays in
the gap list. A spec citation of a publication gets `work: <key>`, and its `read` may not say more than the
register.

## What the check fails on

A public function with no entry that is not in the gap list; a complete function in the gap list; a gap
name that is not in `first-gaps.txt`; a name that does not exist in `src/`; a ref that names no work; a
missing `via` or heading; a direct or via ref without a locator; a written file that differs from what
`--write` gives. A new public function comes with its entry and its method section (see AGENTS.md).
