/* Own declarations of the Excel C API used by the XLL. They come from the public
 * interface facts of the Excel C API reference (see PROVENANCE.md), in own words.
 * The Microsoft SDK header is not used, not read and not copied.
 *
 * 64-bit Windows only. There is one calling convention on x64, so no keyword for it is
 * written. XCHAR is a 16-bit code unit. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

typedef wchar_t XCHAR;
_Static_assert(sizeof(XCHAR) == 2, "XCHAR must be 16 bits (Windows)");
_Static_assert(sizeof(void *) == 8, "the XLL is for 64-bit Windows only");

/* Value kinds (xltype). */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000
};

/* Error codes of a cell. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of the callback. */
enum { xlretSuccess = 0 };

/* Function numbers. The special numbers have the bit xlSpecial set; without it Excel
 * does not know them. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlFree = 0 | xlSpecial,
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial
};

typedef struct xloper12 XLOPER12;

/* Layout on 64-bit Windows: the value union is 24 bytes. Its largest member is the
 * area reference (a 2-byte count, 2 bytes of padding, and 4 int of 4 bytes: 20 bytes,
 * rounded to 8 -> 24). The kind field follows at offset 24 and 4 bytes of padding make
 * the size 32. This XLL uses only the members listed; the pad member keeps the size. */
struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            XLOPER12 *lparray;
            int32_t rows;
            int32_t columns;
        } array;
        unsigned char pad[24];
    } val;
    uint32_t xltype;
};

_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype follows the 24-byte union");

/* Signature of the callback that the Excel process exports. */
typedef int (*xll_callback12)(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *res);

#endif
