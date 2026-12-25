Review fail = rustfmt diffs in capi/src/lib.rs. Plan: cargo fmt, run gate, commit.
clippy+fmt fixed in capi lib and tests/system.rs; running gate
- 2026-12-25T02:25:38Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/system.rs, docs/worker-notes/demand-5c22cbe933ef434f83ffb3c16e777bc3.md, python/pyrmathroots/_system.py.
gate: MEX lint missing-prototypes on copy_* helpers; making static in generator
- 2026-12-25T02:27:39Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/system.rs, docs/worker-notes/demand-5c22cbe933ef434f83ffb3c16e777bc3.md, matlab/src/mex_core.h, python/pyrmathroots/_system.py.
- 2026-12-25T02:28:39Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/system.rs, docs/worker-notes/demand-5c22cbe933ef434f83ffb3c16e777bc3.md, matlab/src/mex_core.h, python/pyrmathroots/_system.py.
gate: fixing ruff findings in python/pyrmathroots/_system.py and __init__.pyi
