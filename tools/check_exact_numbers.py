# Exact fractions stay ratios; cited marks sources, exact-ok marks limits or constant tables.
"""Check decimal Rust literals without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

_TOKEN = re.compile(
    r"(?P<block>/\*)|(?P<comment>//[^\n]*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<number>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)[a-zA-Z0-9_]*"
    r"|[0-9][0-9_]*(?:\.(?:[0-9][0-9_]*|(?![.\w])))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[a-zA-Z_][a-zA-Z0-9_]*)?)"
    r"|(?P<word>[^\W\d]\w*)",
)
_DECIMAL = re.compile(r"(?:\.|[eE]|f(?:32|64)$)")
_MARK = re.compile(r"^(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)$")


@dataclass(frozen=True)
class Literal:
    """A numeric token and its original location."""

    text: str
    line: int


def blank(text: str) -> str:
    """Hide a non-code span while preserving its line boundaries."""
    return re.sub(r"[^\n]", " ", text)


def block_end(source: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(source) and depth:
        pair = source[position : position + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            position += 2
        else:
            position += 1
    return position


def token_end(source: str, match: re.Match[str]) -> int:
    """Extend comment and raw-string openers to their closing delimiters."""
    if match.lastgroup == "block":
        return block_end(source, match.start())
    if match.group("raw") is not None:
        end = '"' + match.group("hashes")
        found = source.find(end, match.end())
        return len(source) if found < 0 else found + len(end)
    return match.end()


def code_and_comments(source: str) -> tuple[str, dict[int, str]]:
    """Mask comments and quoted literals, retaining actual line comments for marks."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    line = 1
    while match := _TOKEN.search(source, position):
        gap = source[position : match.start()]
        pieces.append(gap)
        line += gap.count("\n")
        end = token_end(source, match)
        text = source[match.start() : end]
        if match.lastgroup == "comment":
            comments[line] = text[2:].strip()
        is_code = match.lastgroup in {"number", "word"}
        pieces.append(text if is_code else blank(text))
        line += text.count("\n")
        position = end
    pieces.append(source[position:])
    return "".join(pieces), comments


def literals(line: str, number: int) -> list[Literal]:
    """Find decimal tokens, excluding base integers and tuple field indices."""
    result = []
    for match in _TOKEN.finditer(line):
        text = match.group()
        if match.lastgroup != "number" or text.startswith(("0x", "0o", "0b")):
            continue
        prefix = line[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        if re.search(r"(?:u|i)(?:8|16|32|64|128|size)$", text):
            continue
        if _DECIMAL.search(text):
            result.append(Literal(text, number))
    return result


def is_exact(text: str) -> bool:
    """Test the reduced decimal denominator for a power of two, using integers."""
    value = re.sub(r"_?f(?:32|64)$", "", text).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def update_marks(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Apply a line or block mark and report exemption and missing mark text."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    mark = _MARK.fullmatch(comment)
    if mark is None:
        return bool(active), False
    kind, reason = mark.groups()
    if kind.endswith("-begin"):
        active.add(kind.removesuffix("-begin"))
    return bool(active) or bool(reason.strip()), not reason.strip()


def check_text(source: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals in production code."""
    code, comments = code_and_comments(source)
    errors: list[str] = []
    active: set[str] = set()
    for number, line in enumerate(code.splitlines(), 1):
        if line.strip() == "#[cfg(test)]":
            break
        exempt, missing = update_marks(comments.get(number, ""), active)
        if missing:
            errors.append(f"{path}:{number}: mark requires text after the colon")
        errors.extend(
            f"{path}:{literal.line}: literal {literal.text} is not exact; use a fraction or mark"
            for literal in literals(line, number)
            if not exempt and not is_exact(literal.text)
        )
    return errors


def self_test() -> None:
    """Exercise every required passing and failing Rust form in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000 + 3usize + 2isize",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        "\u03b10.1; \u03b11e7;",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "1.0\n#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '0'; '\\n'; '\\u{30}'; '\\x30'",
        'br##"0.1 // cited:"##; c"0.1"',
        '"#[cfg(test)]"; /* #[cfg(test)] */ 1.0',
        "1. + 2_f64 + 0.0625e+2 + 0.000_976_562_5",
    )
    for source in passes:
        assert not check_text(source, "memory.rs"), source
    for source in failing_cases():
        assert check_text(source, "memory.rs"), source
    expected = "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333\n}", "memory.rs") == [expected]
    assert not check_text("fn f() {\n1.0 / 3.0\n}", "memory.rs")
    print("check_exact_numbers self-test: ok")


def failing_cases() -> tuple[str, ...]:
    """Return required failures and boundary cases that must not hide literals."""
    return (
        "1..0.1",
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "2.0; // cited:",
        "2.0; // exact-ok:",
        "// exact-ok-begin:",
        "// cited-begin: x\n1.0\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin: x\n0.1\n// exact-ok-end\n0.1",
        "/* // cited: x */ 0.1",
        '"// cited: x"; 0.1',
        'r#"#[cfg(test)]"#;\n0.1',
        "fn f<'a>() { 0.1; }",
        "/* first\n /* 0.1 */\n */\n0.1",
        "// cited: x\n0.1",
        "0.1; // cited:   ",
        '"0.1"; 0.1',
        'r###"0.1"###; 0.1',
    )


def check_scope(root: Path) -> list[str]:
    """Read the declared files relative to the repository root, failing closed."""
    errors: list[str] = []
    scope = root / "tools/exact_scope.txt"
    for entry in scope.read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run either the self-test or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(Path(__file__).resolve().parent.parent)
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}")
        return 1
    for error in errors:
        print(error)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
