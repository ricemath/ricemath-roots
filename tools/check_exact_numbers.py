#!/usr/bin/env python3
# Exact fractions stay integer ratios; cited marks sources, exact-ok marks limits or constant tables.
"""Check decimal Rust literals without rounding their decimal values."""


def self_test() -> None:
    """Exercise the required Rust forms and diagnostic contract in memory."""
    for source in ("1.0 / 3.0", "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1"):
        assert not check_text(source, "memory.rs"), source
    expected = (
        "memory.rs:2: literal 0.3333333333333333 is not exact; "
        "use a fraction or mark"
    )
    assert check_text("fn f() {\n0.3333333333333333\n}", "memory.rs") == [expected]


if __name__ == "__main__":
    self_test()
