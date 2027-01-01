# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points R1 to R14, rows).

## 1. Sources (provenance)

1. Read only the code sources in `PROVENANCE.md` (today: SciPy 1.16.3, BSD-3-Clause, for the test problems,
   the behaviour and route X; mpmath for the oracle). To add one: check its licence, then add a row first.
2. **Source denylist. Do not read, run or copy:** Numerical Recipes (any edition, book code or text), the ACM
   TOMS algorithm 748 Fortran code (ACM licence), GSL and any other GPL or LGPL code, the source of Boost
   (Boost.Math root finders included). The papers of the methods may be read, under rule 6. SciPy
   (BSD-3-Clause) and MINPACK (BSD-like) are allowed.
3. Write the Rust code new from the description of the method. SciPy is a reference for behaviour and for
   the oracle, not a text to translate line by line.
4. Dependencies of the library: `libm` (approved 2026-11-28, owner decision) and `ricemath-core`
   (imported as `num_core`; approved 2026-12-01, owner decision D44: build `ricemath-core` and use it as a
   dependency in all crates). No other dependency and no dev-dependency without the owner's approval.
   Tests may call `libm` and `ricemath-core` (normal dependencies).
5. Code and comments name no build box, no person other than the copyright holder, and no development
   branch.
6. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source
   works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and
   others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace
   each formula and number to a source that was read; a number from memory is not a source. A free paper
   gives us the formula, not the right to copy its text, tables or figures. The formula is published in
   the paper; the paper does not make its text public domain.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the problem definitions in
   `tools/oracle/problems.py`. Never type a fixture value.
2. Solver rows may not change `tests/fixtures/`, `tools/oracle/` or `tests/common/`. If a fixture looks
   wrong, stop and report it; do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O (mpmath bisection at 60 digits) and route
   X (scipy's own `brentq` and `toms748` on scipy's own functions) share no code with the crate.
5. The fixture header names the generator, its version, the Python, mpmath, scipy and numpy versions, the
   date and the precision. The tolerances of the routes are defined in that header and in
   `tests/common/replay.rs`, not in a solver test.
6. The generator needs mpmath and scipy. The gate does not run it and needs neither.

## 3. One file set per row

1. A solver row edits only its own module file (`src/<module>.rs`), its own test file
   (`tests/<module>.rs`) and its own spec file(s) (`spec/<function>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/options.rs`, `src/outcome.rs`, `tests/common/`, `tools/`,
   `README.md`, `PLAN.md` or `Cargo.toml`.
2. The stub module doc gives the signature to write. Keep it exactly.
3. When the function exists, set `status: implemented` in its spec. `tools/check_specs.py` checks this.
4. A row adds at most 400 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `forbid(unsafe_code)` in the default build; only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with `// SAFETY:`.
5. Start with the failing test.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (a classical method with no source text).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. The papers were not read for the seed: their citations are `read: via scipy` or
   `read: via` the plan.

6. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
   `docs/methods/<module>.md`, or a gap line that is already in `docs/bibliography/first-gaps.txt`. Run
   `python3 -I tools/bibliography.py --write`, then `--check` (in the gate). See `docs/bibliography/README.md`.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`; it allocates nothing; all transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public solver has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/replay.rs`.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline`
   and needs only cargo and python3 (standard library).
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

8. The Alire crate `ada/` ports the public API in Ada 2022 (no `[[depends-on]]`; tests use AUnit); Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`), may add up to 8 new files, keep the Ada steps of `tools/gate.sh` green, write a lint exception only as `pragma Warnings (Off, "<text>", Reason => "<why>")` or `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<why>")` with its `Exempt_Off`, and mark each unit `SPARK_Mode => On` or `Off` with a reason.

9. The Perl dist `perl/` (Math::RiceMath::Roots) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), may add up to 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

10. The MATLAB/Octave functions `matlab/` (namespace `+ricemath/+roots`) call the C library through one MEX gateway generated by `tools/matlab/gen_mex.py` into `matlab/generated/` (never edit it by hand); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), may add up to 8 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

11. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `ROOTS`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

12. The Java package `java/` binds the C library with the final Java 22 Foreign Function and Memory API, no JNI and no third-party dependency. Java rows edit `java/`, `tools/gate.sh`, and the user pages and page checker for the document row; add at most 30 new files. Compile with `--release 22 -Xlint:all -Werror`, run plain Java main tests with `--enable-native-access=ALL-UNNAMED`, and run `javadoc -Xdoclint:all` without warnings. A missing Java tool fails the gate; do not download or skip it.

13. The Kotlin package `kotlin/` (`com.ricemath.roots.kotlin`) wraps the Java classes of `java/` and does no calculation. It is for the desktop and server JVM (Java 22 or later), not Android. Kotlin rows edit `kotlin/`, `tools/gate.sh`, and the user pages and page checker for the document row; add at most 30 new files. Compile with `kotlinc -Werror`, run the plain test programs (`TestMainKt`) with `--enable-native-access=ALL-UNNAMED`. A missing `kotlinc` fails the gate; do not download or skip it.

14. A task that adds a function to the C header (`capi/include/ricemath_roots.h`) adds a line to `docs/language-coverage.md` for each language that does not offer it. The coverage tests of Kotlin, PHP, Swift and Visual Basic read the header and that table, and fail on a function that has neither a call nor a line. No Swift test may skip: a missing variable or library throws an error, and the Swift step of `tools/gate.sh` fails on a skipped test or on zero executed tests.

15. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 30 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, rows, later work |
| `src/float.rs`, `src/options.rs`, `src/outcome.rs` | The shared API (seed; rows do not edit) |
| `src/bisect.rs` | Bisection (seed) |
| `src/<solver>.rs` | One module per planned solver; the stub doc names its row and signature |
| `tests/common/` | Test problem catalog, fixture reader, replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | Problem definitions (mpmath) and the fixture generator |
| `spec/` | One spec per public solver |

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

A Rust test that reads a joined file gets its text at run time from `python3 -I tools/parts.py --show NAME`
(`std::process::Command`, `current_dir` is `CARGO_MANIFEST_DIR`), because `cargo test --offline` must also pass in a fresh clone
where `tools/parts.py --write` never ran. Use no `include_str!` and no `read_to_string` of a joined file. A test that reads
files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
