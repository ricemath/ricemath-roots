# Compare each binding with the C declarations after the shared library build.
step "Language functions: regression tests"
node tests/language_functions.mjs
step "Language functions: self-test"
python3 -I tools/check_language_functions.py --self-test
step "Language functions: head"
python3 -I tools/check_language_functions.py
step "Language functions: C shared library exports"
python3 -I tools/check_language_functions.py --exports target/release/libricemath_roots_capi.so
