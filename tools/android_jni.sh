#!/usr/bin/env bash
# Builds the JNI layer of android/ and runs its tests on the JVM with -Xcheck:jni.
# Needs target/python/release/libricemath_roots_capi.so and target/python/catalog_results.tsv
# (the Python step of the gate makes them). A warning of -Xcheck:jni is a failure.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in cc java javac kotlinc python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed" >&2; exit 1; }
done
LIBDIR="$PWD/target/python/release"
CATALOG="$PWD/target/python/catalog_results.tsv"
[ -f "$LIBDIR/libricemath_roots_capi.so" ] || { echo "ERROR: $LIBDIR/libricemath_roots_capi.so is missing" >&2; exit 1; }
JAVA_HOME_DIR="$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")"
KOTLIN_STDLIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$KOTLIN_STDLIB" ] || { echo "ERROR: kotlin-stdlib.jar not found next to kotlinc" >&2; exit 1; }
OUT=target/android
mkdir -p "$OUT/classes" "$OUT/lib"
python3 -I tools/gen_jni.py --check
CFLAGS=(-std=c99 -Wall -Wextra -Werror -fPIC -shared -I"$JAVA_HOME_DIR/include" -I"$JAVA_HOME_DIR/include/linux" -Icapi/include)
LINK=(-L"$LIBDIR" -lricemath_roots_capi "-Wl,-rpath,$LIBDIR")
cc "${CFLAGS[@]}" android/src/main/c/ricemath_roots_jni.c "${LINK[@]}" -o "$OUT/lib/libricemath_roots_jni.so"
cc "${CFLAGS[@]}" android/src/test/c/catalog_jni.c "${LINK[@]}" -o "$OUT/lib/libricemath_roots_catalog_jni.so"
kotlinc -Werror -jvm-target 17 -cp "$KOTLIN_STDLIB" -d "$OUT/classes" \
  android/src/main/kotlin/com/ricemath/roots/android/*.kt android/src/test/kotlin/com/ricemath/roots/android/*.kt
for test in coverage errors systems callbacks threads sources "replay $CATALOG"; do
  # shellcheck disable=SC2086
  java -Xcheck:jni --enable-native-access=ALL-UNNAMED -Djava.library.path="$PWD/$OUT/lib" \
    -cp "$OUT/classes:$KOTLIN_STDLIB" com.ricemath.roots.android.TestMainKt $test 2>&1 | tee "$OUT/run.log"
  if [ "${PIPESTATUS[0]}" -ne 0 ]; then echo "ERROR: android test $test failed" >&2; exit 1; fi
  if grep -qE "WARNING in native method|WARNING: JNI|FATAL ERROR" "$OUT/run.log"; then echo "ERROR: -Xcheck:jni warning in test $test" >&2; exit 1; fi
done
echo "Android JNI layer: all tests passed with -Xcheck:jni"
