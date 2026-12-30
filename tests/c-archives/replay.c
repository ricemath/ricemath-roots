/* Replay the existing core fixture results through a staged C library.
 * Catalog callbacks come from a separate baseline test library, never the archive.
 * Compare fields, not struct padding; NaN payloads are not API results.
 */
#include "ricemath_roots.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#include <windows.h>
static HMODULE catalog;
static void load_failed(const char *what, const char *path) {
    fprintf(stderr, "replay: %s '%s' failed (GetLastError %lu)\n", what, path, (unsigned long)GetLastError());
    exit(2);
}
static void symbol(void *out, size_t size, const char *name) {
    FARPROC address = GetProcAddress(catalog, name);
    if (address == NULL || size != sizeof(address)) {
        fprintf(stderr, "replay: missing catalog function %s (GetLastError %lu)\n", name, (unsigned long)GetLastError());
        exit(2);
    }
    memcpy(out, &address, size);
}
#else
#include <dlfcn.h>
static void *catalog;
static void load_failed(const char *what, const char *path) {
    const char *error = dlerror();
    fprintf(stderr, "replay: %s '%s' failed: %s\n", what, path, error != NULL ? error : "unknown dlerror");
    exit(2);
}
static void symbol(void *out, size_t size, const char *name) {
    void *address = dlsym(catalog, name);
    if (address == NULL || size != sizeof(address)) {
        const char *error = dlerror();
        fprintf(stderr, "replay: missing catalog function %s: %s\n", name, error != NULL ? error : "dlsym returned NULL");
        exit(2);
    }
    memcpy(out, &address, size);
}
#endif
static rm_roots_fn value64;
static rm_roots_fn_f32 value32;
static rm_roots_fn_d1 d1_64;
static rm_roots_fn_d1_f32 d1_32;
static rm_roots_fn_d2 d2_64;
static rm_roots_fn_d2_f32 d2_32;
static uint64_t bits64(double x) { uint64_t u; memcpy(&u, &x, sizeof(u)); return u; }
static uint32_t bits32(float x) { uint32_t u; memcpy(&u, &x, sizeof(u)); return u; }
static double number(const char *s) {
    uint64_t u = strtoull(s, NULL, 16);
    double x;
    memcpy(&x, &u, sizeof(x));
    return x;
}
static void check(int condition, const char *field) {
    if (!condition) { fprintf(stderr, "replay mismatch: %s\n", field); exit(1); }
}
#define CHECK_BITS(T, BITS, X, S) \
    check(strcmp(S, "nan") == 0 ? isnan(X) : (uint64_t)BITS((T)(X)) == strtoull(S, NULL, 16), S)

#define PRECISION(NAME, T, OPT, RESULT, BRACKET, SUFFIX, VALUE, D1, D2, BITS) \
static void NAME(char **f, uint32_t index, double a, double b, double x0) { \
    OPT options; RESULT out = {0}; BRACKET bracket = {0}; int32_t code = -1; \
    check(rm_roots_options_default##SUFFIX(&options) == 0, "options"); \
    if (strcmp(f[0], "E") == 0) { \
        uint64_t ua = strtoull(f[3], NULL, 16), ub = strtoull(f[4], NULL, 16); \
        T lo, hi; \
        if (sizeof(T) == sizeof(double)) { \
            lo = (T)number(f[3]); hi = (T)number(f[4]); \
        } else { \
            uint32_t u32a = (uint32_t)ua, u32b = (uint32_t)ub; float fa, fb; \
            memcpy(&fa, &u32a, sizeof(fa)); memcpy(&fb, &u32b, sizeof(fb)); \
            lo = (T)fa; hi = (T)fb; \
        } \
        code = rm_roots_expand_bracket##SUFFIX(VALUE, &index, lo, hi, (T)2, 60, &bracket); \
        check(code == atoi(f[5]), "expansion status"); \
        if (code == 0) { \
            CHECK_BITS(T, BITS, bracket.lo, f[6]); CHECK_BITS(T, BITS, bracket.hi, f[7]); \
            CHECK_BITS(T, BITS, bracket.f_lo, f[8]); CHECK_BITS(T, BITS, bracket.f_hi, f[9]); \
            check(bracket.evaluations == strtoul(f[10], NULL, 10), "expansion evaluations"); \
        } \
        return; \
    } \
    if (strcmp(f[3], "bisect") == 0) code = rm_roots_bisect##SUFFIX(VALUE, &index, (T)a, (T)b, &options, &out); \
    if (strcmp(f[3], "brent") == 0) code = rm_roots_brent##SUFFIX(VALUE, &index, (T)a, (T)b, &options, &out); \
    if (strcmp(f[3], "toms748") == 0) code = rm_roots_toms748##SUFFIX(VALUE, &index, (T)a, (T)b, &options, &out); \
    if (strcmp(f[3], "chandrupatla") == 0) code = rm_roots_chandrupatla##SUFFIX(VALUE, &index, (T)a, (T)b, &options, &out); \
    if (strcmp(f[3], "itp") == 0) code = rm_roots_itp##SUFFIX(VALUE, &index, (T)a, (T)b, &options, &out); \
    if (strcmp(f[3], "ridders") == 0) code = rm_roots_ridders##SUFFIX(VALUE, &index, (T)a, (T)b, &options, &out); \
    if (strcmp(f[3], "newton") == 0) code = rm_roots_newton##SUFFIX(D1, &index, (T)a, (T)b, (T)x0, &options, &out); \
    if (strcmp(f[3], "halley") == 0) code = rm_roots_halley##SUFFIX(D2, &index, (T)a, (T)b, (T)x0, &options, &out); \
    check(code == atoi(f[4]), "solver status"); \
    if (code == 0 || code == 4) { \
        CHECK_BITS(T, BITS, out.root, f[5]); CHECK_BITS(T, BITS, out.value, f[6]); \
        CHECK_BITS(T, BITS, out.lo, f[7]); CHECK_BITS(T, BITS, out.hi, f[8]); \
        check(out.iterations == strtoul(f[9], NULL, 10), "iterations"); \
        check(out.evaluations == strtoul(f[10], NULL, 10), "evaluations"); \
        check(out.stop == atoi(f[11]), "stop"); \
    } \
}
PRECISION(replay64, double, rm_roots_options, rm_roots_result, rm_roots_bracket,
          , value64, d1_64, d2_64, bits64)
PRECISION(replay32, float, rm_roots_options_f32, rm_roots_result_f32, rm_roots_bracket_f32,
          _f32, value32, d1_32, d2_32, bits32)

int main(int argc, char **argv) {
    char line[4096];
    double a = 0, b = 0, x0 = 0;
    uint32_t index = 0;
    unsigned rows = 0, problems = 0;
    check(argc == 2, "catalog library argument");
#ifdef _WIN32
    catalog = LoadLibraryA(argv[1]);
    if (catalog == NULL) load_failed("LoadLibrary of catalog helper", argv[1]);
#else
    catalog = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (catalog == NULL) load_failed("dlopen of catalog helper", argv[1]);
#endif
    symbol(&value64, sizeof(value64), "rm_roots_catalog_f");
    symbol(&value32, sizeof(value32), "rm_roots_catalog_f_f32");
    symbol(&d1_64, sizeof(d1_64), "rm_roots_catalog_fd1");
    symbol(&d1_32, sizeof(d1_32), "rm_roots_catalog_fd1_f32");
    symbol(&d2_64, sizeof(d2_64), "rm_roots_catalog_fd2");
    symbol(&d2_32, sizeof(d2_32), "rm_roots_catalog_fd2_f32");
    while (fgets(line, sizeof(line), stdin) != NULL) {
        char *fields[16], *token = strtok(line, "\t\r\n");
        unsigned count = 0;
        while (token != NULL && count < 16) {
            fields[count++] = token; token = strtok(NULL, "\t\r\n");
        }
        check(count >= 2, "row length");
        if (strcmp(fields[0], "END") == 0) {
            check(rows == strtoul(fields[1], NULL, 10), "total rows");
            check(problems == 204 && rows > 3000, "complete catalog");
            printf("C archive replay: %u calls with equal baseline bits (f64 and f32)\n", rows);
            return 0;
        }
        if (strcmp(fields[0], "P") == 0) {
            check(count == 8, "problem row");
            index = (uint32_t)strtoul(fields[1], NULL, 10);
            check(index == problems++, "problem order");
            a = number(fields[4]); b = number(fields[5]); x0 = number(fields[6]);
            continue;
        }
        check(count == (strcmp(fields[0], "R") == 0 ? 12U : 11U), "result row");
        check(index == strtoul(fields[2], NULL, 10), "problem index");
        if (strcmp(fields[1], "f64") == 0) replay64(fields, index, a, b, x0);
        else { check(strcmp(fields[1], "f32") == 0, "precision"); replay32(fields, index, a, b, x0); }
        ++rows;
    }
    check(0, "missing END row");
    return 1;
}
