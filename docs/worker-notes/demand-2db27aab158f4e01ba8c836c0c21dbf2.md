Goal: cut batch row from 586 added lines to <= 400 (post-check bloat finding), keeping behaviour, tests and gate green.
Plan: read the 4 files, remove duplication (driver, kernel, tests), run tests, gate, commit.
