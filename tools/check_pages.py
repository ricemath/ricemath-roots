#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Standard library only. Run `python3 -I tools/check_pages.py` or `... --self-test`.
"""
import glob
import re
import sys

R = "https://github.com/ricemath/ricemath-roots/blob/main/"
U = R + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** "
    + " | ".join(
        f"[{n}]({R}{p})" if not p.startswith("#") else f"[{n} (under construction)]({U}{p[1:]})"
        for n, p in [
            ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
            ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
            ("R", "#r"), ("Perl", "docs/perl.md"), ("Java", "#java"), ("Ada", "docs/ada.md"),
            ("Kotlin", "#kotlin"), ("Fortran", "#fortran"), ("MATLAB and Octave", "docs/matlab.md"),
            ("C# and .NET", "#csharp"), ("Excel", "#excel"), ("PHP", "#php"), ("Swift", "#swift"),
            ("Visual Basic", "#vb"),
        ]
    )
)
FOOTER = f"""---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({R}LICENSE-MIT) or the [Apache Licence 2.0]({R}LICENSE-APACHE), at your option.

<!-- user-page -->"""
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGE_GLOBS = ["docs/*.md", "docs/pages/*.md"]
NOT_IN = re.compile(r"^Not in this language:\s*(.*)$", re.M)


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_functions(lib_text):
    """Lower-case names from the `pub use` lines of src/lib.rs (types start with a capital)."""
    names = []
    for m in re.finditer(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", lib_text, re.M):
        for n in re.split(r"[{},\s]+", m.group(1)):
            if n and n[0].islower():
                names.append(n)
    return sorted(set(names))


def sections(text):
    """Map the normalised name of each `###` header to the text below it."""
    out = {}
    parts = re.split(r"^### (.+)$", text, flags=re.M)
    for i in range(1, len(parts), 2):
        out[parts[i].strip()] = parts[i + 1].split("\n## ")[0]
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*\s*(.+?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def match(header, funcs):
    n = norm(header.split("(")[0].split()[0] if header.split() else header)
    fs = {norm(f): f for f in funcs}
    if n in fs:
        return fs[n]
    if n.startswith("new") and n[3:] in fs:
        return fs[n[3:]]
    return None


def check_functions(text, funcs):
    faults = []
    secs = {match(h, funcs): b for h, b in sections(text).items() if match(h, funcs)}
    for f in funcs:
        if f not in secs:
            faults.append(f"no ### header for function {f}")
        elif not plain(secs[f]):
            faults.append(f"no In plain words paragraph for function {f}")
    return faults, {f: plain(b) for f, b in secs.items()}


def check_user_page(text, funcs, paras, release_notes=True):
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    if release_notes and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text.split("\n## Technical notes")[0]
    body = body.replace(LANGUAGES, "").replace(FOOTER, "")
    for b in BANNED:
        if b in body:
            faults.append(f"banned text: {b}")
    left_out = set()
    for m in NOT_IN.finditer(text):
        left_out |= {norm(n) for n in re.split(r"[,\s]+", m.group(1)) if n}
    done = set()
    for h, b in sections(text).items():
        f = match(h, funcs)
        if f:
            done.add(f)
            if plain(b) != paras.get(f):
                faults.append(f"the In plain words paragraph of {f} differs from functions.md")
    for f in funcs:
        if f not in done and norm(f) not in left_out:
            faults.append(f"function {f} has no section and no Not in this language line")
    return faults


def run():
    def read(p):
        with open(p, encoding="utf-8") as fh:
            return fh.read()
    funcs = crate_functions(read("src/lib.rs"))
    if not funcs:
        return ["no public function found in src/lib.rs"]
    fn_text = read("docs/pages/functions.md")
    faults, paras = check_functions(fn_text, funcs)
    out = [f"docs/pages/functions.md: {f}" for f in faults]
    files = sorted(set(PAGES + [p for g in PAGE_GLOBS for p in glob.glob(g)]))
    for p in files:
        try:
            text = read(p)
        except OSError:
            continue
        if MARK not in text:
            continue
        name = p.rsplit("/", 1)[-1]
        if name == "under-construction.md":
            fs = check_user_page(text, [], {}, release_notes=False)
        elif name == "functions.md":
            fs = check_user_page(text, [], {}, release_notes=False)
        else:
            fs = check_user_page(text, funcs, paras)
        out += [f"{p}: {f}" for f in fs]
    return out


def self_test():
    funcs = ["rafter_length", "slope"]
    fn = "## G\n### rafter_length\n**In plain words:** One. Two.\n\n**Inputs:** x\n### slope\n**In plain words:** Three.\n"
    faults, paras = check_functions(fn, funcs)
    assert faults == [], faults
    assert paras == {"rafter_length": "One. Two.", "slope": "Three."}
    assert check_functions("### slope\n**In plain words:** A.\n", funcs)[0] == ["no ### header for function rafter_length"]
    assert check_functions("### rafter_length\n### slope\n**In plain words:** A.\n", funcs)[0] == [
        "no In plain words paragraph for function rafter_length"]
    page = (f"# P\n{LANGUAGES}\n## Release notes\n### RafterLength\n**In plain words:** One. Two.\n\n"
            f"### NewSlope\n**In plain words:** Three.\n\n{FOOTER}\n")
    assert check_user_page(page, funcs, paras) == []
    bad = check_user_page(page.replace("One. Two.", "One."), funcs, paras)
    assert bad == ["the In plain words paragraph of rafter_length differs from functions.md"], bad
    assert any("missing" in f and "Languages" in f for f in check_user_page(page.replace(LANGUAGES, ""), funcs, paras))
    assert any("footer" in f for f in check_user_page(page.replace("Kevin J. Rice, who", "X, who"), funcs, paras))
    assert any("Release notes" in f for f in check_user_page(page.replace("## Release notes", "## News"), funcs, paras))
    assert any("banned text: mutants" in f for f in check_user_page(page.replace("# P", "# P mutants"), funcs, paras))
    tech = page.replace(FOOTER, "## Technical notes\nmutants and fixture.\n\n" + FOOTER)
    assert check_user_page(tech, funcs, paras) == []
    gone = page.split("### NewSlope")[0] + FOOTER
    assert check_user_page(gone, funcs, paras) == ["function slope has no section and no Not in this language line"]
    assert check_user_page(gone + "\nNot in this language: Slope\n", funcs, paras) == []
    assert crate_functions("pub use a::{Float, b, c};\npub use d::e;\npub use f::G;\n") == ["b", "c", "e"]
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run()
    for p in problems:
        print(f"ERROR: {p}", file=sys.stderr)
    if problems:
        sys.exit(1)
    print("check_pages ok")
