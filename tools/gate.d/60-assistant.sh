# Descriptions for assistants: an entry for each public function of the Python package, true examples, a word search.
step "Assistant descriptions: build the C library of the Python step"
cargo build --offline --locked --release -p ricemath-roots-capi --features catalog --target-dir target/python
step "Assistant descriptions: self-test"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" python3 -I tools/check_assistant.py pyrmathroots --self-test
step "Assistant descriptions: head"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ROOTS_LIB="$PWD/target/python/release/libricemath_roots_capi.so" python3 -I tools/check_assistant.py pyrmathroots
