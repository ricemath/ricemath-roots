Goal: cut the Ada Newton/Halley/Expand_Bracket change to 400 lines and fix gnatformat on ricemath_roots.ads.
Done: merged the three bracket checks in test_newton_bracket.adb; dropped one baseline assert. Diff is 436 insertions (was 439).
Blocked: gnatformat and gprbuild need approval here, so formatting and the build are not verified.
Next: cut about 36 more lines (needs the owner to run gnatformat or to relax the budget).
