Continue the bracket expansion review repair in the assigned checkout.
Read the repository plan, rules, and provenance before changing the replay test.
Reproduce the failing fixture replays, then choose root-relative start intervals within each fixture bracket.
Keep the fixed-centre implementation and fixtures unchanged; run focused tests and the declared gate.
Record used/skipped rows and expansion evaluation totals for the launcher commit.
Reproduced both failing replays (2 f64 rows and 7 f32 rows); changed only the replay interval construction and added fixture-bracket containment assertion.
Focused bracket tests pass: f64 used 204/skipped 0, expansion 2216, combined 7436 (bisection baseline 9492); f32 used 193/skipped 0, expansion 2078, combined 5339 (baseline 6156). Running full gate next.
Completed: tools/gate.sh exited 0 with final line GATE GREEN; fixtures/spec checks, formatting, clippy, standard/no_std host tests, and docs passed. Microcontroller build skipped because its target is absent. No product or fixture changes; measured totals above are ready for the launcher commit message.
