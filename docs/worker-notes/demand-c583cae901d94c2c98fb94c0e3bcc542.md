Resolve the three launcher merge conflicts while preserving both sides' behavior and documentation.
Fix the reported C lint failures without suppressing checks or changing fixture data.
Run focused checks, then the declared tools/gate.sh command and record its result.
Keep the authorized checkout and leave git metadata to the launcher.
Resolved all three conflict blocks: retained base smoke-test helpers, branch boolean checks and braces, and updated batch kernel docs for runtime SIMD selection. Focused C lint is running.
Focused clang-tidy passed; full gate passed fixture/spec checks, formatting, clippy, C lint, JavaScript/Python/shell lint and is compiling workspace tests. An extra focused cargo command rejected mixed --doc/--test flags; the gate runs both correctly.
