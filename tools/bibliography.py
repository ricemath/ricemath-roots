"""Source register of the public functions.

--check finds a gap or a stale file, --write makes the files.

Reads docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/methods/*.md,
docs/missing-citations.txt and docs/bibliography/first-gaps.txt. Standard library only.
Usage: python3 -I tools/bibliography.py (--check | --write) [--root DIR]
"""

import re
import sys
import tomllib
from pathlib import Path

FN_RE = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
IMPL_RE = re.compile(r"^impl(?:<.*?>)?\s+(?:[\w:<>, ']+?\s+for\s+)?(\w+)")
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc",
            "dataset": "misc", "web": "misc", "code": "misc"}
MARK = ("<!-- bibliography:start -->", "<!-- bibliography:end -->")
LINK = "https://github.com/ricemath/ricemath-roots/blob/main/"


def public_functions(root: Path) -> dict[str, tuple[Path, int]]:
    """Return name -> (file, line index) of each public function; methods are `Type::name`."""
    found: dict[str, tuple[Path, int]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        impl = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                m = IMPL_RE.match(line)
                impl = m.group(1) if m else None
            elif line.startswith("}"):
                impl = None
            m = FN_RE.match(line)
            if m:
                name = m.group(2) if not m.group(1) else f"{impl}::{m.group(2)}"
                found[name] = (path, i)
    return found


def read_lines(path: Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines (reason may be empty)."""
    out: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                out[name.strip()] = reason.strip()
    return out


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def method_section(root: Path, ref: str) -> str | None:
    """Return the text of the section `docs/methods/<module>.md#<anchor>`, or None."""
    path, _, anchor = ref.partition("#")
    file = root / path
    if not file.is_file() or not anchor:
        return None
    text = file.read_text(encoding="utf-8").split("\n")
    for i, line in enumerate(text):
        m = re.match(r"(#+)\s+(.*)", line)
        if m and slug(m.group(2)) == anchor:
            end = len(text)
            for j in range(i + 1, len(text)):
                n = re.match(r"(#+)\s", text[j])
                if n and len(n.group(1)) <= len(m.group(1)):
                    end = j
                    break
            return "\n".join(text[i:end])
    return None


class Register:
    """The register files of one repository root."""

    def __init__(self, root: Path) -> None:
        """Read the register files under root."""
        self.root = root
        self.faults: list[str] = []
        self.fns = public_functions(root)
        bib = root / "docs/bibliography"
        self.works = tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
        self.entries = tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
        self.gaps = read_lines(root / "docs/missing-citations.txt")
        self.first = set(read_lines(bib / "first-gaps.txt"))

    def entry(self, name: str) -> dict | None:
        """Return the entry of a function, or the entry of its type's `Type::*`."""
        if name in self.entries:
            return self.entries[name]
        return self.entries.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None

    def section(self, e: dict) -> str | None:
        """Return the method section of an entry."""
        return method_section(self.root, e.get("method", ""))

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Say whether a function is complete under the rules of the register."""
        e = self.entry(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        text = self.section(e)
        if text is None:
            return False
        if kind == "definition":
            return "Definition:" in text
        if kind == "derived":
            return "Derivation:" in text
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator") not in (None, "", "missing")
            and r.get("role") != "see-also"
            for r in e.get("refs", [])
        )

    def check(self) -> list[str]:
        """Return the faults of the register."""
        for key, w in self.works.items():
            if w.get("kind") not in WORK_KINDS or not w.get("title") or not w.get("authors") \
                    or not w.get("checked"):
                self.faults.append(f"works.toml [{key}]: needs kind, authors, title, year, checked")
        for name, e in self.entries.items():
            self.check_entry(name, e)
        self.check_coverage()
        self.check_gaps()
        self.check_specs()
        self.check_written()
        return self.faults

    def check_coverage(self) -> None:
        """Each public function has an entry or a gap line."""
        f = self.faults
        for name in self.fns:
            if self.entry(name) is None and name not in self.gaps:
                f.append(f"{name}: no entry in functions.toml and not in missing-citations.txt;"
                         " write an entry and a method section, or add a gap line")
            elif self.entry(name) is not None and not self.complete(name) and name not in self.gaps:
                f.append(f"{name}: not complete and not in missing-citations.txt;"
                         f" add `{name}<TAB>reason` or finish the entry")

    def check_gaps(self) -> None:
        """Check that the gap lists name real functions and only get shorter."""
        f = self.faults
        for name in self.gaps:
            if self.complete(name):
                f.append(f"{name}: complete but still in missing-citations.txt; remove the line")
            if name not in self.first:
                f.append(f"{name}: in missing-citations.txt but not in first-gaps.txt;"
                         " a new gap is not allowed")
            if not self.exists(name):
                f.append(f"{name}: in missing-citations.txt but not a public name in src/")
        for name in self.first:
            if not self.exists(name):
                f.append(f"{name}: in first-gaps.txt but not a public name in src/")

    def exists(self, name: str) -> bool:
        """Say whether a register name is a public function of src/."""
        if name.endswith("::*"):
            return any(n.startswith(name[:-1]) for n in self.fns)
        return name in self.fns

    def check_entry(self, name: str, e: dict) -> None:
        """Check the keys of one entry."""
        f = self.faults
        if not self.exists(name):
            f.append(f"{name}: entry names no public function of src/; remove or rename it")
        if e.get("kind") not in KINDS:
            f.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if e.get("kind") == "same-as":
            if e.get("of") not in self.entries and e.get("of") not in self.gaps:
                f.append(f"{name}: `of` must name a function with an entry or a gap line")
            if e.get("refs"):
                f.append(f"{name}: a same-as entry has no refs")
            return
        if self.section(e) is None:
            f.append(f"{name}: method section {e.get('method', '(none)')} is missing;"
                     " write docs/methods/<module>.md#<heading>")
        for r in e.get("refs", []):
            self.check_ref(name, r)

    def check_ref(self, name: str, r: dict) -> None:
        """Check one ref of an entry."""
        f = self.faults
        if r.get("work") not in self.works:
            f.append(f"{name}: ref names no work in works.toml: {r.get('work')}")
        if r.get("read") not in READS or r.get("role") not in ROLES:
            f.append(f"{name}: ref needs read in {sorted(READS)} and role in {sorted(ROLES)}")
        if r.get("read") == "via" and r.get("via") not in self.works:
            f.append(f"{name}: ref with read via needs `via` = the key of the work that was read")
        if r.get("read") in ("direct", "via") and not r.get("locator"):
            f.append(f"{name}: a direct or via ref to {r.get('work')} needs a locator")

    def register_read(self, key: str) -> int:
        """Return the highest read rank of a work in the register."""
        return max([RANK.get(r.get("read"), 0) for e in self.entries.values()
                    for r in e.get("refs", []) if r.get("work") == key] or [0])

    def check_specs(self) -> None:
        """Check that a spec citation with `work:` does not read more than the register."""
        for path in sorted((self.root / "spec").rglob("*.yaml")):
            work = read = None
            lines = path.read_text(encoding="utf-8").splitlines()
            lines.append("  - source:")
            for line in lines:
                if line.startswith("  - source:"):
                    if work is not None and RANK.get(read or "none", 0) > self.register_read(work):
                        self.faults.append(f"{path.name}: citation of {work} says read {read};"
                                           " the register says less; lower it or fix the register")
                    work = read = None
                m = re.match(r"\s+work:\s*\"?([\w-]+)", line)
                if m:
                    work = m.group(1)
                    if work not in self.works:
                        self.faults.append(f"{path.name}: work {work} is not in works.toml")
                        work = None
                m = re.match(r"\s+read:\s*(\w+)", line)
                if m:
                    read = m.group(1)

    def users(self, key: str) -> list[str]:
        """Return the functions that have a ref to a work."""
        return sorted(
            n
            for n, e in self.entries.items()
            if any(r.get("work") == key for r in e.get("refs", []))
        )

    def ref_text(self, r: dict) -> str:
        """Return one plain line for a ref."""
        w = self.works.get(r.get("work", ""))
        if w is None:
            return f"unknown work {r.get('work')}"
        state = {"direct": "read directly", "none": "not read"}.get(r["read"], "")
        if r["read"] == "via":
            via = self.works.get(r.get("via", ""), {})
            state = f"not read; taken from {via.get('title', r.get('via'))}"
        first = w["authors"][0].split(",")[0]
        more = " and others" if len(w["authors"]) > 1 else ""
        loc = "" if r.get("locator") in (None, "", "missing") else f", {r['locator']}"
        return f"{first}{more} ({w.get('year', 'n.d.')}), {w['title']}{loc} ({state}; {r['role']})"

    def item_path(self, name: str) -> str:
        """Return the rustdoc path of a function: the crate root when src/lib.rs re-exports it."""
        where = self.fns.get(name)
        if where is None or "::" in name:
            return f"crate::{name}"
        stem = where[0].stem
        lib = (self.root / "src" / "lib.rs").read_text(encoding="utf-8")
        if re.search(rf"pub use {stem}::(\{{[^}}]*\b{name}\b[^}}]*\}}|{name});", lib):
            return f"crate::{name}"
        return f"crate::{stem}::{name}"

    def rustdoc(self, name: str) -> list[str]:
        """Return the lines of the `# References` section of a function."""
        e = self.entry(name) or {}
        lines = ["# References", ""]
        if e["kind"] == "same-as":
            lines.extend((f"Same method as [`{self.item_path(e['of'])}()`]; see its sources.", ""))
        body = []
        if e["kind"] != "same-as":
            body.extend("- " + self.ref_text(r) for r in e.get("refs", []))
            if not e.get("refs"):
                what = "definition" if e["kind"] == "definition" else "derivation"
                body.append(f"- No outside source: {e['kind']} (the {what} is in the method page).")
            body.append(f"- Method: {e['method']}")
        if name in self.gaps:
            body.append(f"- Gap: {self.gaps[name]}")
        if e.get("note"):
            body.append(f"- Note: {e['note']}")
        return lines + (["```text", *body, "```"] if body else [])

    def outputs(self) -> tuple[dict[Path, str], str]:
        """Return the generated files and the README line."""
        bib = []
        for key, w in sorted(self.works.items()):
            kind = BIB_TYPE[w["kind"]]
            fields = {"author": " and ".join(w["authors"]), "title": "{" + w["title"] + "}",
                      "year": str(w.get("year", ""))}
            for k, b in (("container", "journal" if kind == "article" else "howpublished"),
                         ("volume", "volume"), ("issue", "number"), ("pages", "pages"),
                         ("publisher", "publisher"), ("edition", "edition"), ("doi", "doi"),
                         ("url", "url")):
                if w.get(k):
                    fields[b] = str(w[k])
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields.items() if v)
            bib.append(f"@{kind}{{{key},\n{body}\n}}\n")
        intro = (
            "Each work below has the functions that use it and what was read. A work with the state"
            ' "nobody read it" is not a source yet: its functions are in the gap list.'
            " This page is made by `tools/bibliography.py --write`."
        )
        page = ["# Bibliography", "", intro, ""]
        for key, w in sorted(self.works.items()):
            cite = (
                f"{'; '.join(w['authors'])} ({w.get('year', 'n.d.')}). {w['title']}."
                + "".join(f" {w[k]}." for k in ("container", "publisher") if w.get(k))
                + (f" doi {w['doi']}." if w.get("doi") else "")
            )
            page += [f"## {key}", "", cite, "", f"Checked: {w['checked']}.", ""]
            reads = {
                r["read"]
                for e in self.entries.values()
                for r in e.get("refs", [])
                if r["work"] == key
            }
            plain = (
                "read directly by the authors of the code" if "direct" in reads else
                "not read; only taken from another source" if "via" in reads else "nobody read it"
            )
            used = ", ".join(f"`{n}`" for n in self.users(key)) or "no function"
            page += [f"Read state: {plain}.", "", "Used by: " + used + ".", ""]
        done = sum(1 for n in self.fns if self.complete(n))
        stats = (
            f"Source register: {done} of {len(self.fns)} public functions show a complete"
            " source and method; the others are in the gap list."
            f" See the [bibliography]({LINK}docs/pages/bibliography.md)."
        )
        return {self.root / "docs/bibliography/works.bib": "\n".join(bib),
                self.root / "docs/pages/bibliography.md": "\n".join(page).rstrip() + "\n"}, stats

    def edited(self) -> dict[Path, str]:
        """Return the new text of the files edited in place (rustdoc, functions.md, README)."""
        gen, stats = self.outputs()
        out = gen.copy()
        for name, (path, i) in sorted(self.fns.items(), key=lambda kv: (str(kv[1][0]), -kv[1][1])):
            if self.entry(name) is None:
                continue
            out[path] = self.with_refs(out.get(path, path.read_text(encoding="utf-8")), name, i)
        fp = self.root / "docs/pages/functions.md"
        if fp.exists():
            out[fp] = self.sources_lines(fp.read_text(encoding="utf-8"))
        rp = self.root / "README.md"
        if rp.exists():
            t = rp.read_text(encoding="utf-8")
            if MARK[0] in t and MARK[1] in t:
                a, b = t.index(MARK[0]), t.index(MARK[1])
                out[rp] = t[:a] + MARK[0] + "\n" + stats + "\n" + t[b:]
            else:
                self.faults.append(f"README.md: add the two lines {MARK[0]} and {MARK[1]}")
        return out

    def with_refs(self, text: str, name: str, i: int) -> str:
        """Return the file text with the `# References` part of the function at line i replaced."""
        lines = text.split("\n")
        m = FN_RE.match(lines[i])
        ind = m.group(1) if m else ""
        top = i
        while top > 0 and lines[top - 1].strip().startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].strip().startswith("///"):
            start -= 1
        for k in range(start, top):
            if lines[k].strip() == "/// # References":
                del lines[(k - 1 if lines[k - 1].strip() == "///" else k):top]
                break
        end = start
        while end < len(lines) and lines[end].strip().startswith("///"):
            end += 1
        lines[end:end] = [f"{ind}///"] + [f"{ind}/// {t}".rstrip() for t in self.rustdoc(name)]
        return "\n".join(lines)

    def sources_lines(self, text: str) -> str:
        """Put a `**Sources:**` line at the end of each function section of functions.md."""
        lines = text.split("\n")
        out, i = [], 0
        heads = [k for k, ln in enumerate(lines) if ln.startswith("#")]
        while i < len(lines):
            m = re.match(r"### (\S+)$", lines[i])
            if not m or (self.entry(m.group(1)) is None and m.group(1) not in self.gaps):
                if not lines[i].startswith("**Sources:**"):
                    out.append(lines[i])
                i += 1
                continue
            nxt = next((h for h in heads if h > i), len(lines))
            body = [ln for ln in lines[i:nxt] if not ln.startswith("**Sources:**")]
            while body and not body[-1].strip():
                body.pop()
            name = m.group(1)
            e = self.entry(name)
            if e is None:
                s = "not written yet (listed in the gap list)."
            elif e["kind"] == "same-as":
                s = f"same method as `{e['of']}`."
            else:
                s = "; ".join(self.ref_text(r) for r in e.get("refs", [])) or (
                    f"{e['kind']}, derived in the method page"
                )
                s += f". Method: `{e['method']}`."
            if name in self.gaps:
                s += f" Gap: {self.gaps[name]}."
            out += [*body, "", f"**Sources:** {s}", ""]
            i = nxt
        return "\n".join(out)

    def check_written(self) -> None:
        """Compare each written file with what --write gives."""
        for path, text in self.edited().items():
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                rel = path.relative_to(self.root)
                self.faults.append(f"{rel}: differs from what --write gives;"
                                   " run python3 -I tools/bibliography.py --write")


def main(argv: list[str]) -> int:
    """Run --check or --write; return the exit code."""
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    else:
        root = Path(__file__).resolve().parent.parent
    if "--write" in argv:
        reg = Register(root)
        for path, text in reg.edited().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print("\n".join(reg.faults) or "bibliography written")
        return 1 if reg.faults else 0
    if "--check" not in argv:
        print(__doc__)
        return 2
    faults = Register(root).check()
    print("\n".join(faults) if faults else "bibliography check: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
