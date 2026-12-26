"""Generate the MEX dispatch and record conversion from the public C header."""
import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "matlab/generated/ricemath_roots_mex.c"
def records(header: str) -> str:
    """Copy every ABI record field using its declared scalar type."""
    classes = {"double": "mxDOUBLE_CLASS", "float": "mxSINGLE_CLASS",
               "uint32_t": "mxUINT32_CLASS", "int32_t": "mxINT32_CLASS"}
    output = ["mxArray *rm_number(double value, mxClassID kind) {",
              "    mxArray *result = mxCreateNumericMatrix(1, 1, kind, mxREAL);",
              "    switch (kind) {"]
    output += [f"        case {kind}: *({typ} *)mxGetData(result) = ({typ})value; break;"
               for typ, kind in classes.items() if typ != "double"]
    output += ["        default: *(double *)mxGetData(result) = value; break;",
               "    }", "    return result;", "}"]
    for name, body in re.findall(r"typedef struct (rm_roots_\w+) \{(.*?)\}", header, re.DOTALL):
        if name == "rm_roots_refined":
            continue
        fields = re.findall(r"(double|float|uint32_t|int32_t|char) (\w+)(?:\[64\])?;", body)
        names = ", ".join(f'"{field}"' for _, field in fields)
        # Records that no gateway function returns yet stay non-static, so the strict build
        # finds no unused function.
        storage = "" if "options" in name or "system" in name or "_error" in name else "static "
        output += [f"{storage}mxArray *copy_{name}(const {name} *value) {{",
                   f"    const char *names[] = {{{names}}};",
                   f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, names);"]
        output += [f"    mxSetFieldByNumber(result, 0, {index}, " + (
            f"mxCreateString(value->{field})" if kind == "char" else
            f"rm_number((double)value->{field}, {classes[kind]})") + ");"
            for index, (kind, field) in enumerate(fields)]
        output += ["    return result;", "}"]
    return "\n".join(output)
def solver(name: str, arguments: str, suffix: str) -> tuple[str, str]:
    """Generate one typed solver adapter, selecting its callback shape."""
    cast = "(float)" if suffix else ""
    callback = arguments.split(maxsplit=1)[0]
    shape = "expand" if "max_steps" in arguments else (
        "d2" if "fn_d2" in callback else "d1" if "fn_d1" in callback else "plain")
    count = {"plain": 7, "d1": 8, "d2": 8, "expand": 9}[shape]
    typ = f"rm_roots_{'bracket' if shape == 'expand' else 'result'}{suffix}"
    cb = callback.replace("rm_roots_fn", "rm_callback")
    catalog = callback.replace("rm_roots_fn", "rm_roots_catalog_f").replace("f_d", "fd")
    extra = f", {cast}rm_scalar(in[4])" if shape != "plain" else ""
    extra += ", rm_integer(in[5])" if shape == "expand" else ""
    tail = "" if shape == "expand" else ", &options"
    start = count - 3
    code = [f"static void invoke_{name}{suffix}(int count, const mxArray **in, mxArray **out) {{",
            f"    {typ} result = {{0}}; rm_roots_error{suffix} detail;",
            "    rm_context context = {NULL, 0}; int32_t status;",
            f'    rm_require(count == {count}, "Wrong solver argument count");',
            f"    rm_roots_options{suffix} options = {{{cast}rm_scalar(in[{start}]),",
            f"        {cast}rm_scalar(in[{start + 1}]), rm_integer(in[{start + 2}])}};",
            f"    {callback} callback = {cb};", "    void *ctx = &context;",
            "#ifdef RICEMATH_ROOTS_CATALOG", "    uint32_t index;", "    if (mxIsUint32(in[1])) {",
            "        index = rm_integer(in[1]); ctx = &index;", f"        callback = {catalog};",
            "    } else\n#endif",
            '    { rm_require(mxIsClass(in[1], "function_handle"), "Expected function handle");',
            "      context.handle = mxDuplicateArray(in[1]); }",
            f"    status = rm_roots_{name}_detail{suffix}(callback, ctx,",
            f"        {cast}rm_scalar(in[2]), {cast}rm_scalar(in[3]){extra}{tail},",
            "        &result, &detail);",
            "    if (context.handle != NULL) { mxDestroyArray(context.handle); }",
            "    out[0] = mxCreateString(rm_roots_status_name(status));",
            f"    out[1] = copy_{typ}(&result);",
            f"    out[2] = copy_rm_roots_error{suffix}(&detail);\n}}"]
    if shape == "expand":
        del code[4:6]
    return "\n".join(code), f'    {{"{name}", "{shape}", invoke_{name}{suffix}}},'
def system(name: str, arguments: str) -> tuple[str, str]:
    """Generate the double-precision system adapter; the callbacks come from mex_core.c."""
    jacobian = "jac" in arguments
    count = 7 if jacobian else 6  # name, handles, start vector and three options
    callbacks = ("rm_system_callback, rm_system_jacobian_callback" if jacobian
                 else "rm_system_callback, NULL")
    first = 3 if jacobian else 2
    code = [f"static void invoke_{name}(int count, const mxArray **in, mxArray **out) {{",
            "    rm_system_context context = {NULL, NULL, 0, 0};",
            "    rm_roots_system_result result = {0}; rm_roots_error detail;",
            "    rm_roots_system_options options;", "    int32_t status;", "    uint32_t n;",
            "    uint32_t work_len;",
            "    mxArray *x, *fx; double *work;",
            f'    rm_require(count == {count}, "Wrong system argument count");',
            '    rm_require(mxIsClass(in[1], "function_handle"), "Expected function handle");',
            *(['    rm_require(mxIsClass(in[2], "function_handle"), "Expected Jacobian handle");']
              if jacobian else []),
            (f'    rm_require(mxIsDouble(in[{first}]) && !mxIsComplex(in[{first}]), '
             '"Expected real double start vector");'),
            f"    n = (uint32_t)mxGetNumberOfElements(in[{first}]);",
            "    work_len = rm_roots_system_work_len(n);",
            '    rm_require(work_len > 0, "System size must be 1 to 50");',
            (f"    options.f_tol = rm_scalar(in[{first + 1}]);"
             f" options.x_tol = rm_scalar(in[{first + 2}]);"),
            (f"    options.max_evals = rm_integer(in[{first + 3}]);"
             " options.scale = NULL; options.step = NULL;"),
            "    x = mxCreateDoubleMatrix(n, 1, mxREAL); fx = mxCreateDoubleMatrix(n, 1, mxREAL);",
            "    work = mxCalloc(work_len, sizeof(double));",
            f"    memcpy(mxGetPr(x), mxGetPr(in[{first}]), n * sizeof(double));",
            "    context.handle = mxDuplicateArray(in[1]);",
            *(["    context.jacobian = mxDuplicateArray(in[2]);"] if jacobian else []),
            "    context.size = n;",
            f"    status = rm_roots_{name}({callbacks.split(', ', 1)[0]}, " +
            (f"{callbacks.split(', ', 1)[1]}, " if jacobian else "") +
            "&context, n, mxGetPr(x), mxGetPr(fx), &options, work, work_len, &result, &detail);",
            "    mxFree(work); mxDestroyArray(context.handle);",
            *(["    mxDestroyArray(context.jacobian);"] if jacobian else []),
            "    out[0] = mxCreateString(rm_roots_status_name(status));",
            "    out[1] = copy_rm_roots_system_result(&result);",
            '    mxAddField(out[1], "x"); mxSetField(out[1], 0, "x", x);',
            '    mxAddField(out[1], "fx"); mxSetField(out[1], 0, "fx", fx);',
            "    out[2] = copy_rm_roots_error(&detail);\n}"]
    return "\n".join(code), f'    {{"{name}", "system", invoke_{name}}},'
STURM = {
    # name: (arrays, scalars, output kind)
    "count_real_roots": (1, 0, "u32"), "count_positive_roots": (1, 0, "u32"),
    "count_negative_roots": (1, 0, "u32"), "sign_changes": (1, 0, "u32"),
    "has_multiple_root": (1, 0, "i32"), "root_bound": (1, 0, "f64"),
    "count_real_roots_rational": (2, 0, "u32"), "count_real_roots_in": (1, 4, "u32"),
    "count_real_roots_in_rational": (2, 4, "u32"),
    "isolate_real_roots": (1, 0, "isolate"), "refine_real_roots": (1, 0, "refine"),
    "real_roots": (1, 0, "roots"),
}
CTYPE = {"u32": "uint32_t", "i32": "int32_t", "f64": "double"}
def sturm(name: str, arrays: int, scalars: int, kind: str) -> tuple[str, str]:
    """Generate one adapter of the real root count and isolation functions."""
    args = arrays + scalars + (2 if kind == "refine" else 0)
    code = [f"static void invoke_sturm_{name}(int count, const mxArray **in, mxArray **out) {{",
            "    rm_roots_error detail = {0}; int32_t status; size_t n0 = 0;",
            "    const int64_t *c0 = NULL;"
            + (" size_t n1 = 0; const int64_t *c1 = NULL;" if arrays == 2 else ""),
            f'    rm_require(count == {args + 1}, "Wrong argument count");',
            "    c0 = rm_int64_array(in[1], &n0);"]
    call = ["c0", "n0"]
    if arrays == 2:
        code.append("    c1 = rm_int64_array(in[2], &n1);")
        call += ["c1", "n1"]
    for index in range(scalars):
        call.append(f"rm_int64_scalar(in[{arrays + 1 + index}])")
    if kind in CTYPE:
        code.append(f"    {CTYPE[kind]} value = 0;")
        call.append("&value")
        result = ("rm_number(value, mxDOUBLE_CLASS)" if kind == "f64"
                  else "rm_number((double)value, mxDOUBLE_CLASS)")
        post = []
    elif kind == "isolate":
        code += [
            ("    double pairs[62] = {0}; double lo[31] = {0}; double hi[31] = {0};"
             " size_t found = 0;"),
        ]
        call += ["pairs", "31", "&found"]
        post = [
            ("    for (size_t i = 0; i < found && i < 31; ++i) {"
            " lo[i] = pairs[2 * i]; hi[i] = pairs[2 * i + 1]; }"),
        ]
        result = "rm_pairs(lo, hi, found < 31 ? found : 31)"
    else:
        if kind == "refine":
            code += ["    size_t m = mxGetM(in[2]); size_t i0; const double *iv = mxGetPr(in[2]);",
                     ("    double *pairs; rm_roots_refined *refined; double *a; double *b;"
                     " size_t found = 0;"),
                     ('    rm_require(mxIsDouble(in[2]) && !mxIsComplex(in[2]) &&'
                     ' mxGetN(in[2]) == 2, "Expected an m-by-2 matrix");'),
                     "    pairs = (double *)mxMalloc((2 * m + 2) * sizeof(double));",
                     ("    refined = (rm_roots_refined *)mxMalloc((m + 1) *"
                     " sizeof(rm_roots_refined));"),
                     ("    for (i0 = 0; i0 < m; ++i0) { pairs[2 * i0] = iv[i0]; pairs[2 *"
                     " i0 + 1] = iv[i0 + m]; }")]
            call += ["pairs", "m", "rm_scalar(in[3])", "refined", "m + 1", "&found"]
        else:
            code += ["    rm_roots_refined refined[31]; double *a; double *b; size_t found = 0;"]
            call += ["refined", "31", "&found"]
        post = ["    a = (double *)mxMalloc((found + 1) * sizeof(double));",
                "    b = (double *)mxMalloc((found + 1) * sizeof(double));",
                ("    for (size_t i = 0; i < found; ++i) { a[i] = refined[i].root; b[i] ="
                " refined[i].width; }")]
        result = "rm_pairs(a, b, found)"
    code.append(f"    status = rm_roots_{name}({', '.join(call)}, &detail);")
    code += post
    code += ["    out[0] = mxCreateString(rm_roots_status_name(status));",
             f"    out[1] = status == 0 ? {result} : mxCreateDoubleMatrix(0, 0, mxREAL);",
             "    out[2] = copy_rm_roots_error(&detail);", "}"]
    return "\n".join(code), f'    {{"{name}", "sturm", invoke_sturm_{name}}},'
def generate() -> str:
    """Produce deterministic C from the declared ABI."""
    header = (ROOT / "capi/include/ricemath_roots.h").read_text()
    output = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */",
              '#include "mex_core.h"', "#ifdef RICEMATH_ROOTS_CATALOG"]
    callbacks = re.findall(r"typedef (.*?) \(\*(rm_roots_fn\w*)\)\((.*?)\);", header)
    output += [f"extern {ret} " + name.replace("rm_roots_fn", "rm_roots_catalog_f").replace(
        "f_d", "fd") + f"({args});" for ret, name, args in callbacks]
    output += ["#endif", records(header)]
    for suffix in ("", "_f32"):
        entries = []
        for name, arguments in re.findall(
                rf"int32_t rm_roots_(\w+)_detail{suffix}\((.*?)\);", header, re.DOTALL):
            body, entry = solver(name, arguments, suffix)
            output.append(body)
            entries.append(entry)
        output += [f"const rm_entry rm_table{suffix}[] = {{", *entries,
                   "    {NULL, NULL, NULL}", "};"]
    # Double-precision system solvers have their own table: their input layout differs.
    entries = []
    for name, arguments in re.findall(
            r"int32_t rm_roots_(solve_system(?:_with_jacobian)?)\((.*?)\);", header, re.DOTALL):
        body, entry = system(name, arguments)
        output.append(body)
        entries.append(entry)
    output += ["const rm_entry rm_system_table[] = {", *entries, "    {NULL, NULL, NULL}", "};"]
    entries = []
    for name, (arrays, scalars, kind) in STURM.items():
        assert f"rm_roots_{name}(" in header, name
        body, entry = sturm(name, arrays, scalars, kind)
        output.append(body)
        entries.append(entry)
    output += ["const rm_entry rm_table_sturm[] = {", *entries, "    {NULL, NULL, NULL}", "};"]
    return "\n".join(output) + "\n"
def main() -> int:
    """Write the gateway or compare it with the checked-in generation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    generated = generate()
    if parser.parse_args().check:
        current = OUTPUT.read_text() if OUTPUT.exists() else ""
        lines = [text.splitlines(keepends=True) for text in (current, generated)]
        print("".join(difflib.unified_diff(*lines, fromfile=str(OUTPUT), tofile="fresh")), end="")
        return int(current != generated)
    OUTPUT.write_text(generated)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
