# Solver validation

Each page records where the method comes from, how it is tested, and measured validation results for both float types.

| Solver |
| --- |
| [bisect](bisect.md) |
| [brent](brent.md) |
| [chandrupatla](chandrupatla.md) |
| [expand_bracket](expand_bracket.md) |
| [halley](halley.md) |
| [implicit](implicit.md) |
| [itp](itp.md) |
| [newton](newton.md) |
| [ridders](ridders.md) |
| [solve_system](solve_system.md) |
| [solve_system_with_jacobian](solve_system_with_jacobian.md) |
| [toms748](toms748.md) |

The numbers are made by `cargo run --example validation_report -- target/validation-report.json`. The gate runs this example offline and compares its output with `docs/validation-report.json`. `tests/validation_pages.rs` checks these pages against the specs, report, root function exports, and fixture row counts.

The table lists every public solver with a spec. `tests/validation_pages.rs` checks complete coverage; each listed page must match its spec, report entries, and fixture counts.
