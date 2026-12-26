"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Standard library only. Usage: python3 -I tools/check_pages.py [--self-test]
"""

import re
import sys
from pathlib import Path

R = "https://github.com/ricemath/ricemath-roots/blob/main/"
U = R + "docs/pages/under-construction.md#"
_LINKS = (
    "Rust|README.md;Go|go/README.md;Python|python/README.md;"
    "JavaScript and TypeScript|wasm/js/README.md;C|docs/c-api.md;R|r/README.md;"
    "Perl|docs/perl.md;Java|java/README.md;Ada|docs/ada.md;Kotlin|kotlin/README.md;"
    "Fortran|fortran/README.md;COBOL|cobol/README.md;"
    "MATLAB and Octave|docs/matlab.md;C# and .NET|csharp/README.md;"
    "Excel|docs/excel.md;PHP|php/README.md;"
    "Swift|swift/README.md;Visual Basic|vb/README.md"
)
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{n} (under construction)]({U}{p[1:]})" if p.startswith("#") else f"[{n}]({R}{p})"
    for n, p in (e.split("|") for e in _LINKS.split(";"))
)
LANGUAGES_EXCEL = LANGUAGES.replace(
    f"[Excel (under construction)]({U}excel)", f"[Excel]({R}docs/excel.md)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of "
    "Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({R}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({R}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
_BANNED = (
    "factory-progress,dev-0,PLAN.md,mutants,lint standard,fixture,route O,route X,"
)
BANNED = re.split(",", _BANNED + "not yet published,names no overlap")
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "java/README.md",
    "kotlin/README.md",
    "php/README.md",
    "cobol/README.md",
    "csharp/README.md",
    "swift/README.md",
    "vb/README.md",
    "fortran/README.md",
]
# Functions that a page must also cover, beyond the crate functions of src/lib.rs.
EXTRA_FUNCS = {"fortran/README.md": ["solve_system", "solve_system_with_jacobian"]}
NOT_IN = re.compile(r"^Not in this language:\s*(.*)$", re.MULTILINE)
MULTI = re.MULTILINE
# Install commands that name a package registry. Until the packages are in the registries, a page
# must not give these commands. A release task that publishes a package empties this list.
REGISTRY_INSTALLS = ["composer require ricemath/", "dotnet add package RiceMath."]
INSTALL_PAGES = ["php/README.md", "vb/README.md"]


def norm(name: str) -> str:
    """Compare names without case and without separators."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_functions(lib_text: str) -> list[str]:
    """Return the lower-case names of the `pub use` lines of src/lib.rs (types start upper)."""
    names: set[str] = set()
    for m in re.finditer(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", lib_text, MULTI):
        names.update(
            n for n in re.split(r"[{},\s]+", m.group(1)) if n and n[0].islower()
        )
    return sorted(names)


def sections(text: str) -> dict[str, str]:
    """Map each `###` header to the text below it."""
    parts = re.split(r"^### (.+)$", text, flags=MULTI)
    return {
        parts[i].strip(): parts[i + 1].split("\n## ")[0]
        for i in range(1, len(parts), 2)
    }


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    m = re.search(r"\*\*In plain words:\*\*\s*(.+?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else None


def match(header: str, funcs: list[str]) -> str | None:
    """Return the function that a header names (any case, `_` ignored, Go `New` prefix)."""
    words = header.split("(", 1)[0].split()
    n = norm(words[0]) if words else ""
    n = n.removeprefix("rmroots")  # Fortran and C names: rm_roots_<name>
    by_norm = {norm(f): f for f in funcs}
    if n in by_norm:
        return by_norm[n]
    return by_norm.get(n[3:]) if n.startswith("new") else None


def check_functions(
    text: str, funcs: list[str]
) -> tuple[list[str], dict[str, str | None]]:
    """Check functions.md: a header and a paragraph for each function."""
    found = {match(h, funcs): b for h, b in sections(text).items() if match(h, funcs)}
    faults = []
    for f in funcs:
        if f not in found:
            faults.append(f"no ### header for function {f}")
        elif not plain(found[f]):
            faults.append(f"no In plain words paragraph for function {f}")
    return faults, {f: plain(b) for f, b in found.items()}


def check_user_page(
    text: str,
    funcs: list[str],
    paras: dict[str, str | None],
    *,
    notes: bool = True,
    languages: str = LANGUAGES,
) -> list[str]:
    """Check one page that has the user-page line."""
    faults = []
    if languages not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    if notes and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = (
        text.split("\n## Technical notes", 1)[0]
        .replace(languages, "")
        .replace(FOOTER, "")
    )
    faults += [f"banned text: {b}" for b in BANNED if b in body]
    left_out: set[str] = set()
    for m in NOT_IN.finditer(text):
        left_out |= {norm(n) for n in re.split(r"[,\s]+", m.group(1)) if n}
    done = set()
    for h, b in sections(text).items():
        f = match(h, funcs)
        if f:
            done.add(f)
            if plain(b) != paras.get(f):
                faults.append(
                    f"the In plain words paragraph of {f} differs from functions.md"
                )
    faults += [
        f"function {f} has no section and no Not in this language line"
        for f in funcs
        if f not in done and norm(f) not in left_out
    ]
    return faults


def registry_faults(
    page: str, text: str, banned: list[str] = REGISTRY_INSTALLS
) -> list[str]:
    """Return one fault for each line of a page that gives an install command for a registry."""
    return [
        f"{page}:{n}: install command names a package registry: {cmd}"
        for n, line in enumerate(text.splitlines(), 1)
        for cmd in banned
        if cmd in line
    ]


def run() -> list[str]:
    """Check the repository; return the faults."""
    funcs = crate_functions(Path("src/lib.rs").read_text(encoding="utf-8"))
    if not funcs:
        return ["src/lib.rs: no public function found"]
    fn_text = Path("docs/pages/functions.md").read_text(encoding="utf-8")
    extra = sorted({f for v in EXTRA_FUNCS.values() for f in v} - set(funcs))
    faults, paras = check_functions(fn_text, sorted({*funcs, *extra}))
    out = [f"docs/pages/functions.md: {f}" for f in faults]
    for p in INSTALL_PAGES:
        path = Path(p)
        if path.is_file():
            out += registry_faults(p, path.read_text(encoding="utf-8"))
    files = sorted(
        {
            *PAGES,
            *map(str, Path("docs").glob("*.md")),
            *map(str, Path("docs/pages").glob("*.md")),
        }
    )
    for p in files:
        path = Path(p)
        text = path.read_text(encoding="utf-8") if path.is_file() else ""
        if MARK not in text:
            continue
        own = path.name in ("functions.md", "under-construction.md")
        fs = (
            check_user_page(text, [], {}, notes=False)
            if own
            else check_user_page(
                text,
                sorted({*funcs, *EXTRA_FUNCS.get(p, [])}),
                paras,
                languages=LANGUAGES_EXCEL if path.name == "excel.md" else LANGUAGES,
            )
        )
        out += [f"{p}: {f}" for f in fs]
    return out


def expect(ok: object, what: str) -> None:
    """Stop the self-test with a message when a case is wrong."""
    if not ok:
        sys.exit(f"ERROR: check_pages self-test: {what}")


def self_test() -> None:
    """Run each fault case: all must be found, and a correct page must pass."""
    funcs = ["rafter_length", "slope"]
    fn = (
        "## G\n### rafter_length\n**In plain words:** One. Two.\n\n**Inputs:** x\n"
        "### slope\n**In plain words:** Three.\n"
    )
    faults, paras = check_functions(fn, funcs)
    expect(faults == [] and paras["slope"] == "Three.", "correct functions page")
    expect(
        len(check_functions("### slope\n**In plain words:** A.\n", funcs)[0]) == 1,
        "missing function section",
    )
    expect(
        len(
            check_functions(
                "### rafter_length\n### slope\n**In plain words:** A.\n", funcs
            )[0]
        )
        == 1,
        "missing plain words",
    )
    page = (
        f"# P\n{LANGUAGES}\n## Release notes\n### RafterLength\n**In plain words:** One. "
        f"Two.\n\n### NewSlope\n**In plain words:** Three.\n\n{FOOTER}\n"
    )

    def faults_of(text: str, word: str) -> bool:
        return any(word in f for f in check_user_page(text, funcs, paras))

    expect(check_user_page(page, funcs, paras) == [], "correct page")
    expect(
        faults_of(page.replace("One. Two.", "One."), "differs"), "changed plain words"
    )
    expect(
        faults_of(page.replace(LANGUAGES, ""), "Languages"), "missing Languages line"
    )
    expect(
        faults_of(page.replace("who makes", "who built"), "footer"), "changed footer"
    )
    expect(
        faults_of(page.replace("## Release", "## Old"), "Release notes"),
        "no release notes",
    )
    expect(
        faults_of(page.replace("# P", "# P mutants"), "banned text: mutants"), "banned"
    )
    tech = page.replace(FOOTER, "## Technical notes\nmutants and fixture.\n\n" + FOOTER)
    expect(check_user_page(tech, funcs, paras) == [], "banned text in Technical notes")
    gone = page.split("### NewSlope", 1)[0] + FOOTER
    expect(
        faults_of(gone, "function slope has no section"), "missing function on a page"
    )
    expect(
        check_user_page(gone + "\nNot in this language: Slope\n", funcs, paras) == [],
        "Not in this language line",
    )
    expect(
        crate_functions("pub use a::{Float, b, c};\npub use d::e;\npub use f::G;\n")
        == ["b", "c", "e"],
        "crate function names",
    )
    ex = ["bisect", "solve_system"]
    exp = {"bisect": "A.", "solve_system": "B."}
    fp = f"# P\n{LANGUAGES}\n## Release notes\n### rm_roots_bisect\n**In plain words:** A.\n\n{FOOTER}\n"
    expect(
        any("solve_system has no section" in f for f in check_user_page(fp, ex, exp)),
        "Fortran name rm_roots_ matched; missing solve_system found",
    )
    fp2 = fp.replace(FOOTER, "Not in this language: solve_system\n\n" + FOOTER)
    expect(check_user_page(fp2, ex, exp) == [], "Fortran page with Not in line")
    reg = "# Install\n\n```sh\ncomposer require ricemath/roots\n```\n"
    hits = registry_faults("php/README.md", reg, ["composer require ricemath/"])
    want = "php/README.md:4: install command names a package registry: composer require ricemath/"
    expect(hits == [want], "registry line named")
    dotnet = "dotnet add package RiceMath.Roots\n"
    dotnet_list = ["dotnet add package RiceMath."]
    expect(registry_faults("vb/README.md", dotnet, dotnet_list) != [], "dotnet")
    path_text = "Use a Composer path repository.\n"
    expect(registry_faults("php/README.md", path_text) == [], "path install accepted")
    expect(registry_faults("php/README.md", reg, []) == [], "empty list accepts")
    print("check_pages self-test: 10 fault cases found, 5 correct cases accepted")


def main(argv: list[str]) -> None:
    """Check the pages, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return
    faults = run()
    for f in faults:
        print(f"ERROR: user pages: {f}", file=sys.stderr)
    if faults:
        sys.exit(1)
    print("user pages: ok")


if __name__ == "__main__":
    main(sys.argv)
