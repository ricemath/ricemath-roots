# Repository metadata and release package checks, after the C library build.
step "Repository basics: self-test"
python3 -I tools/parts.py --write
python3 -I tools/bibliography.py --write
python3 -I tools/check_basics.py --self-test
step "Repository basics: head"
python3 -I tools/check_basics.py
step "C library: parts list and pkg-config example in a temporary package"
python3 -I tools/check_basics_package.py
