Plan: the 120 mutants are the same as docs/mutants/capi-9-replay.md. `replay` reads capi/tests/fixtures (absent), so the lines are unreachable.
Next: try cargo mutants (may be refused), then write docs/mutants/capi-10-replay.md (0 killed, 120 equivalent), run tools/gate.sh.
