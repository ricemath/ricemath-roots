# Repository metadata and release package checks, after the C library build.
step "Repository basics: self-test"
python3 -I tools/parts.py --write
python3 -I tools/bibliography.py --write
python3 -I tools/check_basics.py --self-test
step "Repository basics: head"
python3 -I tools/check_basics.py
step "C library: parts list and pkg-config example in a temporary package"
BASICS_STAGE=$(mktemp -d)
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$BASICS_STAGE"' EXIT
CARGO_NET_OFFLINE=true python3 -I tools/make_sbom.py ricemath-roots-capi "$BASICS_STAGE/capi.cdx.json"
mkdir -p "$BASICS_STAGE/include" "$BASICS_STAGE/lib"
cp capi/include/ricemath_roots.h "$BASICS_STAGE/include/"
cp target/release/libricemath_roots_capi.so "$BASICS_STAGE/lib/"
python3 -I tools/c_package_files.py "$BASICS_STAGE" --system linux
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$BASICS_STAGE/lib/pkgconfig" pkg-config --cflags --libs ricemath_roots) \
  -lm -o "$BASICS_STAGE/example"
LD_LIBRARY_PATH="$BASICS_STAGE/lib" "$BASICS_STAGE/example"
