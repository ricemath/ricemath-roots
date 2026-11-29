# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the one-file-set-per-row
rule and the citation rule. They apply to every task here and override convenience.

Short form: never type a fixture value; never read Numerical Recipes, the ACM TOMS 748 code, GSL or other
GPL/LGPL code, or Boost source; a solver row edits only its own module, test and spec files; never write a
citation locator you did not read; do not publish or push; keep `tools/gate.sh` green (`GATE GREEN`).
