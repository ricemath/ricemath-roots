/* Check the user page against registered names and calls through the XLL exports. */
#include <stdio.h>
#include <string.h>
#include <windows.h>

#include "xll_abi.h"

#define DOC_LINE 4096
#define DOC_EXAMPLES 4

typedef XLOPER12 *(*doc_array_fn)(XLOPER12 *);
typedef XLOPER12 *(*doc_quad_fn)(double, double, double);
typedef XLOPER12 *(*doc_poly_fn)(XLOPER12 *, double);

int xll_check_docs(HMODULE xll, const char *const *names, size_t count);

static int doc_export(HMODULE xll, const char *name, void *out)
{
    FARPROC proc = GetProcAddress(xll, name);
    if (proc == NULL) {
        (void)printf("document example: missing export %s\n", name);
        return 0;
    }
    (void)memcpy(out, (const void *)&proc, sizeof proc);
    return 1;
}

/* Copy each result before the next call, which reuses the XLL's result storage. */
static int doc_examples(HMODULE xll, char lines[DOC_EXAMPLES][DOC_LINE])
{
    doc_array_fn count = NULL;
    doc_quad_fn quad = NULL;
    doc_poly_fn poly = NULL;
    XLOPER12 cells[3] = {0};
    XLOPER12 coef = {0};
    const double values[3] = {6.0, -5.0, 1.0};
    const XLOPER12 *r;
    if (!doc_export(xll, "xll_count_real_roots", (void *)&count) ||
        !doc_export(xll, "xll_quadratic", (void *)&quad) ||
        !doc_export(xll, "xll_polynomial", (void *)&poly)) {
        return 0;
    }
    for (size_t i = 0; i < 3U; i++) {
        cells[i].xltype = xltypeNum;
        cells[i].val.num = values[i];
    }
    coef.xltype = xltypeMulti;
    coef.val.array.rows = 1;
    coef.val.array.columns = 3;
    coef.val.array.lparray = cells;
    r = count(&coef);
    if (r == NULL || r->xltype != xltypeNum) {
        return 0;
    }
    (void)snprintf(lines[0], DOC_LINE, "=ROOTS.COUNT_REAL_ROOTS({6,-5,1}) | %.12g", r->val.num);
    r = quad(1.0, -3.0, 2.0);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.columns != 4) {
        return 0;
    }
    (void)snprintf(lines[1], DOC_LINE, "=ROOTS.QUADRATIC(1,-3,2) | %.12g %.12g %.12g %.12g",
                   r->val.array.lparray[0].val.num, r->val.array.lparray[1].val.num,
                   r->val.array.lparray[2].val.num, r->val.array.lparray[3].val.num);
    r = poly(&coef, 100.0);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.columns != 4) {
        return 0;
    }
    (void)snprintf(lines[2], DOC_LINE, "=ROOTS.POLYNOMIAL({6,-5,1},100) | %.12g %.12g %.12g %.12g",
                   r->val.array.lparray[0].val.num, r->val.array.lparray[1].val.num,
                   r->val.array.lparray[2].val.num, r->val.array.lparray[3].val.num);
    r = quad(0.0, 0.0, 0.0);
    if (r == NULL || r->xltype != xltypeErr || r->val.err != xlerrNum) {
        return 0;
    }
    (void)snprintf(lines[3], DOC_LINE, "=ROOTS.QUADRATIC(0,0,0) | #NUM!");
    return 1;
}

static int doc_compare(FILE *page, char lines[DOC_EXAMPLES][DOC_LINE], size_t *number)
{
    char line[DOC_LINE];
    for (size_t i = 0; i <= DOC_EXAMPLES; i++) {
        const char *want = i < DOC_EXAMPLES ? lines[i] : "```";
        (*number)++;
        if (fgets(line, sizeof line, page) == NULL) {
            line[0] = '\0';
        }
        line[strcspn(line, "\r\n")] = '\0';
        if (strcmp(line, want) != 0) {
            (void)printf("docs/excel-xll.md:%llu: first differing line\npage: %s\nXLL:  %s\n",
                         (unsigned long long)*number, line, want);
            return 0;
        }
    }
    return 1;
}

static void doc_names(const char *line, const char *const *names, size_t count,
                      unsigned char *found)
{
    if (strncmp(line, "### ", 4) != 0) {
        return;
    }
    for (size_t i = 0; i < count; i++) {
        char heading[256];
        (void)snprintf(heading, sizeof heading, "`%s`", names[i]);
        if (strstr(line, heading) != NULL) {
            found[i] = 1;
        }
    }
}

/* Each item is a required user instruction or interface explanation. */
static unsigned int doc_safety(const char *line, unsigned int flags)
{
    const char *const required[] = {
        "not signed", "**Owner steps:**", "Properties**", "Unblock", "SmartScreen",
        "public Excel C API reference", "size checks"
    };
    for (size_t i = 0; i < sizeof required / sizeof required[0]; i++) {
        if (strstr(line, required[i]) != NULL) {
            flags |= 1U << i;
        }
    }
    if (strstr(line, "TODO") != NULL) {
        flags |= 128U;
    }
    return flags;
}

int xll_check_docs(HMODULE xll, const char *const *names, size_t count)
{
    char lines[DOC_EXAMPLES][DOC_LINE] = {{0}};
    char line[DOC_LINE];
    unsigned char found[32] = {0};
    size_t number = 0;
    unsigned int safety = 0;
    int marker = 0;
    int ok = 1;
    FILE *page = fopen("docs/excel-xll.md", "r");
    if (page == NULL) {
        (void)printf("document check: cannot open docs/excel-xll.md\n");
        return 0;
    }
    if (count > sizeof found || !doc_examples(xll, lines)) {
        (void)fclose(page);
        return 0;
    }
    for (size_t i = 0; i < DOC_EXAMPLES; i++) {
        (void)puts(lines[i]);
    }
    while (fgets(line, sizeof line, page) != NULL) {
        number++;
        line[strcspn(line, "\r\n")] = '\0';
        doc_names(line, names, count, found);
        safety = doc_safety(line, safety);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            marker++;
            number++;
            if (fgets(line, sizeof line, page) == NULL || strcmp(line, "```text\n") != 0) {
                (void)printf("docs/excel-xll.md:%llu: expected text fence\n", (unsigned long long)number);
                (void)fclose(page);
                return 0;
            }
            if (!doc_compare(page, lines, &number)) {
                (void)fclose(page);
                return 0;
            }
        }
    }
    (void)fclose(page);
    for (size_t i = 0; i < count; i++) {
        if (found[i] == 0U) {
            (void)printf("document check: missing section for %s\n", names[i]);
            ok = 0;
        }
    }
    if (marker != 1) {
        (void)printf("document check: expected one example marker, got %d\n", marker);
        ok = 0;
    }
    if (safety != 127U) {
        (void)puts("document check: missing unsigned-install or declaration guidance, or unfinished text");
        ok = 0;
    }
    return ok;
}
