"""Generate the JNI layer of the Android package from the public C header.

Writes android/src/main/c/ricemath_roots_jni.c and
android/src/main/kotlin/com/ricemath/roots/android/Native.kt. With --check it writes nothing and
fails when a generated file differs. Standard library only.
"""
import argparse
import difflib
import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_roots.h"
C_OUT = ROOT / "android/src/main/c/ricemath_roots_jni.c"
KT_OUT = ROOT / "android/src/main/kotlin/com/ricemath/roots/android/Native.kt"
JNI = "Java_com_ricemath_roots_android_Native_"

SOLVERS = "bisect|brent|toms748|chandrupatla|itp|ridders|newton|halley|expand_bracket"
OFFERED = re.compile(
    r"^rm_roots_(?:(?P<solver>" + SOLVERS + r")(?P<detail>_detail)?(?P<f32>_f32)?"
    r"|(?P<optdef>options_default|system_options_default)(?P<of32>_f32)?"
    r"|(?P<sys>solve_system(?:_with_jacobian)?)(?P<sf32>_f32)?"
    r"|(?P<misc>system_work_len|status_name|version))$")
# Functions of the header that the Kotlin package does not offer (see docs/language-coverage.md).
NOT_OFFERED = re.compile(
    r"^rm_roots_(count_\w+|has_multiple_root|sign_changes|root_bound|isolate_real_roots|refine_real_roots"
    r"|real_roots|quadratic\w*|cubic\w*|polynomial\w*)$")


def camel(symbol: str) -> str:
    """Give the camel-case Kotlin name of a C symbol."""
    parts = symbol.removeprefix("rm_roots_").split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def read_header() -> tuple[list[tuple[str, ...]], dict[str, list[tuple[str, ...]]]]:
    """Read the function declarations and the record layouts of the C header."""
    text = re.sub(r"/\*.*?\*/", "", HEADER.read_text(), flags=re.DOTALL)
    functions = re.findall(
        r"(?m)^(int32_t|uint32_t|size_t|const char \*)\s*(rm_roots_\w+)\s*\(([^)]*)\)\s*;", text)
    structs = {}
    for name, body in re.findall(r"typedef struct (rm_roots_\w+) \{(.*?)\}", text, flags=re.DOTALL):
        structs[name] = re.findall(r"(double|float|uint32_t|int32_t) (\w+);", body)
    return functions, structs


def digest(functions: list[tuple[str, ...]], structs: dict[str, list[tuple[str, ...]]]) -> str:
    """Hash the declarations of the header."""
    canon = repr([(r, n, " ".join(a.split())) for r, n, a in functions])
    canon += repr(sorted(structs.items()))
    return hashlib.sha256(canon.encode()).hexdigest()


class Gen:
    """Collects the C and Kotlin text of the JNI layer."""

    def __init__(self, structs: dict[str, list[tuple[str, ...]]]) -> None:
        """Start with no text and the record layouts of the header."""
        self.structs = structs
        self.c = []
        self.kt = []

    def fields(self, name: str) -> list[tuple[str, ...]]:
        """Give the fields of one record of the header."""
        return self.structs[name]

    # Helpers that copy a record from and to a double array.
    def record_helpers(self) -> str:
        """Give the C helpers that copy option records."""
        out = []
        for name in ("rm_roots_options", "rm_roots_options_f32", "rm_roots_system_options",
                     "rm_roots_system_options_f32"):
            flds = self.fields(name)
            n = len(flds)
            out.append(f"static void rmj_get_{name[9:]}(JNIEnv *env, jdoubleArray a,"
                       f" {name} *o) {{\n"
                       f"    double v[{n}];\n    memset(o, 0, sizeof *o);\n"
                       f"    (*env)->GetDoubleArrayRegion(env, a, 0, {n}, v);\n"
                       f"    if ((*env)->ExceptionCheck(env)) return;")
            for i, (t, f) in enumerate(flds):
                value = f"rmj_u32(v[{i}])" if t == "uint32_t" else f"({t})v[{i}]"
                out.append(f"    o->{f} = " + value + ";")
            out.append("}\n")
        for name in ("rm_roots_options", "rm_roots_options_f32", "rm_roots_system_options",
                     "rm_roots_system_options_f32", "rm_roots_result", "rm_roots_result_f32",
                     "rm_roots_bracket", "rm_roots_bracket_f32", "rm_roots_system_result",
                     "rm_roots_system_result_f32"):
            flds = self.fields(name)
            n = len(flds)
            out.append(f"static void rmj_put_{name[9:]}(JNIEnv *env, jdoubleArray a,"
                       f" const {name} *o) {{\n"
                       f"    double v[{n}];")
            for i, (_, f) in enumerate(flds):
                out.append(f"    v[{i}] = (double)o->{f};")
            out.append(f"    (*env)->SetDoubleArrayRegion(env, a, 0, {n}, v);\n}}\n")
        for name in ("rm_roots_error", "rm_roots_error_f32"):
            flds = self.fields(name)
            n = len(flds)
            out.append(f"static void rmj_put_{name[9:]}(JNIEnv *env, jdoubleArray a,"
                       f" jbyteArray reason,\n"
                       f"    const {name} *o) {{\n    double v[{n}];")
            for i, (_, f) in enumerate(flds):
                out.append(f"    v[{i}] = (double)o->{f};")
            out.append(f"    (*env)->SetDoubleArrayRegion(env, a, 0, {n}, v);\n"
                       "    if ((*env)->ExceptionCheck(env)) return;\n"
                       "    (*env)->SetByteArrayRegion(env, reason, 0, 64,"
                       " (const jbyte *)o->reason);\n}\n")
        return "\n".join(out)


PREAMBLE = (r"""
typedef struct rmj_ctx {
    JNIEnv *env;
    jobject fn, jac;
    jmethodID mid, mid_jac;
    jarray xa, oa, ja;
    jint n;
    jthrowable err;
} rmj_ctx;

/* The exception of a callback is kept, the solve is stopped, and the exception is thrown """
r"""after the call. */
static void rmj_catch(rmj_ctx *c) {
    c->err = (*c->env)->ExceptionOccurred(c->env);
    (*c->env)->ExceptionClear(c->env);
}

static int rmj_bind(rmj_ctx *c, jobject fn, const char *sig, jmethodID *mid) {
    jclass k = (*c->env)->GetObjectClass(c->env, fn);
    if (k == NULL) return 0;
    *mid = (*c->env)->GetMethodID(c->env, k, "call", sig);
    return *mid != NULL;
}

/* A count outside the range of uint32_t becomes the largest value, so the C cast has no """
r"""undefined case. */
static uint32_t rmj_u32(double v) {
    return (v >= 0.0 && v <= 4294967295.0) ? (uint32_t)v : 4294967295u;
}

static void rmj_oom(JNIEnv *env) {
    jclass k = (*env)->FindClass(env, "java/lang/OutOfMemoryError");
    if (k != NULL) (*env)->ThrowNew(env, k, "work area");
}
""")

TYPES = {
    "": ("double", "jdouble", "Double", "D", "DoubleArray", "Double"),
    "_f32": ("float", "jfloat", "Float", "F", "FloatArray", "Float"),
}


def trampolines() -> str:
    """Give the C trampolines that call back into Kotlin."""
    out = []
    for suf, (ct, jt, jn, _, _, _) in TYPES.items():
        out.append(f"""static {ct} rmj_fn{suf}({ct} x, void *p) {{
    rmj_ctx *c = p;
    {jt} r;
    if (c->err != NULL) return NAN;
    r = (*c->env)->Call{jn}Method(c->env, c->fn, c->mid, x);
    if ((*c->env)->ExceptionCheck(c->env)) {{ rmj_catch(c); return NAN; }}
    return r;
}}
""")
        for k, outs in (("d1", ("v", "d1")), ("d2", ("v", "d1", "d2"))):
            params = "".join(f", {ct} *{o}" for o in ("value", "d1", "d2")[: len(outs)])
            body = "".join(f"    *{o} = NAN;\n" for o in ("value", "d1", "d2")[: len(outs)])
            names = ("value", "d1", "d2")[: len(outs)]
            copy = "".join(f"    *{o} = b[{i}];\n" for i, o in enumerate(names))
            out.append(f"""static void rmj_{k}{suf}({ct} x, void *p{params}) {{
    rmj_ctx *c = p;
    {ct} b[3];
{body}    if (c->err != NULL) return;
    (*c->env)->CallVoidMethod(c->env, c->fn, c->mid, x, (j{ct}Array)c->oa);
    if ((*c->env)->ExceptionCheck(c->env)) {{ rmj_catch(c); return; }}
    (*c->env)->Get{jn}ArrayRegion(c->env, (j{ct}Array)c->oa, 0, 3, b);
    if ((*c->env)->ExceptionCheck(c->env)) {{ rmj_catch(c); return; }}
{copy}}}
""")
        out.append(f"""static int32_t rmj_sys_call{suf}(rmj_ctx *c, jobject fn, jmethodID \
mid, const {ct} *x, {ct} *out,
    jint nout) {{
    {ct} b[2500];
    jboolean ok;
    if (c->err != NULL) return 0;
    (*c->env)->Set{jn}ArrayRegion(c->env, (j{ct}Array)c->xa, 0, c->n, x);
    ok = (*c->env)->CallBooleanMethod(c->env, fn, mid, (j{ct}Array)c->xa, (j{ct}Array)c->oa);
    if ((*c->env)->ExceptionCheck(c->env)) {{ rmj_catch(c); return 0; }}
    (*c->env)->Get{jn}ArrayRegion(c->env, (j{ct}Array)c->oa, 0, nout, b);
    if ((*c->env)->ExceptionCheck(c->env)) {{ rmj_catch(c); return 0; }}
    memcpy(out, b, (size_t)nout * sizeof(*b));
    return ok ? 1 : 0;
}}

static int32_t rmj_sysf{suf}(const {ct} *x, {ct} *out, void *p) {{
    rmj_ctx *c = p;
    return rmj_sys_call{suf}(c, c->fn, c->mid, x, out, c->n);
}}

static int32_t rmj_sysj{suf}(const {ct} *x, {ct} *out, void *p) {{
    rmj_ctx *c = p;
    return rmj_sys_call{suf}(c, c->jac, c->mid_jac, x, out, c->n * c->n);
}}
""")
    return "\n".join(out)


def solver_tail(g: Gen, symbol: str, body: list[str], call: list[str],
                kind: tuple[str, str, bool]) -> None:
    """Add the call, the result copy and the return of one solver to the C text."""
    shape, suf, detail = kind
    body.append("    memset(&r, 0, sizeof r);\n    memset(&e, 0, sizeof e);")
    call_args = ", ".join(call)
    body.extend((
        f"    st = {symbol}({call_args});",
        "    if (c.err != NULL) { (*env)->Throw(env, c.err); return 0; }",
        f"    rmj_put_{shape}{suf}(env, out, &r);",
    ))
    if detail:
        body.append(f"    rmj_put_error{suf}(env, det, reason, &e);")
    body.append("    return st;\n}\n")
    g.c.append("\n".join(body))


def solver_fn(g: Gen, symbol: str, m: re.Match[str]) -> None:
    """Add the C and Kotlin text of one solver."""
    kind = m["solver"]
    detail = bool(m["detail"])
    suf = "_f32" if m["f32"] else ""
    _, jt, jn, sg, _, kj = TYPES[suf]
    name = camel(symbol)
    deriv = {"newton": "d1", "halley": "d2"}.get(kind)
    shape = "result"
    if kind == "expand_bracket":
        shape = "bracket"
    args = ["jobject f"]
    call = [f"rmj_fn{suf}" if not deriv else f"rmj_{deriv}{suf}", "&c"]
    scalars = ["a", "b"] + (["x0"] if deriv else []) + (["factor"] if shape == "bracket" else [])
    for s in scalars:
        args.append(f"{jt} {s}")
        call.append(s)
    if shape == "bracket":
        args.append("jlong max_steps")
        call.append("rmj_u32((double)max_steps)")
    else:
        args.append("jdoubleArray opts")
        call.append("&o")
    args.append("jdoubleArray out")
    call.append("&r")
    if detail:
        args += ["jdoubleArray det", "jbyteArray reason"]
        call.append("&e")
    struct = f"rm_roots_{shape}{suf}"
    sig = {"": "(D)D", "_f32": "(F)F"}[suf]
    bind = f'rmj_bind(&c, f, "{sig}", &c.mid)'
    setup = ""
    if deriv:
        arr = f"New{jn}Array(env, 3)"
        bind = f'rmj_bind(&c, f, "({sg}[{sg})V", &c.mid)'
        setup = f"    c.oa = (*env)->{arr};\n    if (c.oa == NULL) return 0;\n"
    body = [f"JNIEXPORT jint JNICALL {JNI}{name}(JNIEnv *env, jclass cls, {', '.join(args)}) {{",
            f"    rmj_ctx c;\n    {struct} r;\n    rm_roots_error{suf} e;\n    int32_t st;"]
    if shape == "result":
        body.append(f"    rm_roots_options{suf} o;")
    body += ["    (void)cls;", "    memset(&c, 0, sizeof c);", "    c.env = env;", "    c.fn = f;",
             f"    if (!{bind}) return 0;" + ("\n" + setup.rstrip("\n") if setup else "")]
    if shape == "result":
        body.append(f"    rmj_get_options{suf}(env, opts, &o);\n"
                    "    if ((*env)->ExceptionCheck(env)) return 0;")
    solver_tail(g, symbol, body, call, (shape, suf, detail))
    fobj = {None: "DoubleFn", "d1": "DerivFn", "d2": "DerivFn"}[deriv] + ("F32" if suf else "")
    kk = [f"f: {fobj}"] + [f"{s}: {kj}" for s in scalars]
    kk.extend(("maxSteps: Long" if shape == "bracket" else "opts: DoubleArray",
               "out: DoubleArray"))
    if detail:
        kk += ["det: DoubleArray", "reason: ByteArray"]
    g.kt.append(f"    @JvmStatic external fun {name}({', '.join(kk)}): Int")


def system_fn(g: Gen, symbol: str, m: re.Match[str]) -> None:
    """Add the C and Kotlin text of one system solver."""
    suf = "_f32" if m["sf32"] else ""
    ct, _, jn, sg, ja, _ = TYPES[suf]
    jac = "with_jacobian" in symbol
    name = camel(symbol)
    fobj = "SystemFn" + ("F32" if suf else "")
    args = ["jobject f"] + (["jobject jacobian"] if jac else []) + [
        "jint n", f"j{ct}Array x", f"j{ct}Array fx", "jdoubleArray opts", f"j{ct}Array scale",
        f"j{ct}Array step", "jdoubleArray out", "jdoubleArray det", "jbyteArray reason"]
    kk = ["f: " + fobj] + (["jacobian: " + fobj] if jac else []) + [
        "n: Int", f"x: {ja}", f"fx: {ja}", "opts: DoubleArray", f"scale: {ja}?", f"step: {ja}?",
        "out: DoubleArray", "det: DoubleArray", "reason: ByteArray"]
    callf = f"{symbol}(rmj_sysf{suf}, " + (f"rmj_sysj{suf}, " if jac else "") + \
        "&c, (uint32_t)un, xb, fxb, &o, work, wl, &r, &e)"
    jbind = ""
    if jac:
        jbind = (f'    c.jac = jacobian;\n'
                 f'    if (!rmj_bind(&c, jacobian, "([{sg}[{sg})Z", &c.mid_jac)) return 0;\n')
    body = f"""JNIEXPORT jint JNICALL {JNI}{name}(JNIEnv *env, jclass cls, {', '.join(args)}) {{
    rmj_ctx c;
    {ct} xb[50], fxb[50], sb[50], tb[50];
    {ct} *work = NULL;
    uint32_t wl;
    jint un = (n < 1 || n > RM_ROOTS_MAX_UNKNOWNS) ? 0 : n;
    rm_roots_system_options{suf} o;
    rm_roots_system_result{suf} r;
    rm_roots_error{suf} e;
    int32_t st;
    (void)cls;
    memset(&c, 0, sizeof c);
    memset(&r, 0, sizeof r);
    memset(&e, 0, sizeof e);
    memset(xb, 0, sizeof xb);
    memset(fxb, 0, sizeof fxb);
    c.env = env;
    c.fn = f;
    c.n = un;
    if (!rmj_bind(&c, f, "([{sg}[{sg})Z", &c.mid)) return 0;
{jbind}    c.xa = (*env)->New{jn}Array(env, un > 0 ? un : 1);
    c.oa = (*env)->New{jn}Array(env, un > 0 ? un * un : 1);
    if (c.xa == NULL || c.oa == NULL) return 0;
    rmj_get_system_options{suf}(env, opts, &o);
    if ((*env)->ExceptionCheck(env)) return 0;
    if (un > 0) {{
        (*env)->Get{jn}ArrayRegion(env, x, 0, un, xb);
        if ((*env)->ExceptionCheck(env)) return 0;
    }}
    o.scale = NULL;
    o.step = NULL;
    if (scale != NULL) {{
        (*env)->Get{jn}ArrayRegion(env, scale, 0, un, sb);
        if ((*env)->ExceptionCheck(env)) return 0;
        o.scale = sb;
    }}
    if (step != NULL) {{
        (*env)->Get{jn}ArrayRegion(env, step, 0, un, tb);
        if ((*env)->ExceptionCheck(env)) return 0;
        o.step = tb;
    }}
    wl = rm_roots_system_work_len((uint32_t)un);
    work = malloc((size_t)(wl > 0 ? wl : 1) * sizeof *work);
    if (work == NULL) {{ rmj_oom(env); return 0; }}
    st = {callf};
    free(work);
    if (c.err != NULL) {{ (*env)->Throw(env, c.err); return 0; }}
    if (un > 0) {{
        (*env)->Set{jn}ArrayRegion(env, x, 0, un, xb);
        (*env)->Set{jn}ArrayRegion(env, fx, 0, un, fxb);
    }}
    rmj_put_system_result{suf}(env, out, &r);
    rmj_put_error{suf}(env, det, reason, &e);
    return st;
}}
"""
    g.c.append(body)
    g.kt.append(f"    @JvmStatic external fun {name}({', '.join(kk)}): Int")


def misc_fn(g: Gen, symbol: str, m: re.Match[str]) -> None:
    """Add the C and Kotlin text of one other function."""
    name = camel(symbol)
    if m["optdef"]:
        suf = "_f32" if m["of32"] else ""
        struct = ("rm_roots_system_options" if "system" in symbol else "rm_roots_options") + suf
        g.c.append(f"""JNIEXPORT jint JNICALL {JNI}{name}(JNIEnv *env, jclass cls, \
jdoubleArray out) {{
    {struct} o;
    int32_t st;
    (void)cls;
    memset(&o, 0, sizeof o);
    st = {symbol}(&o);
    rmj_put_{struct[9:]}(env, out, &o);
    return st;
}}
""")
        g.kt.append(f"    @JvmStatic external fun {name}(out: DoubleArray): Int")
    elif m["misc"] == "system_work_len":
        g.c.append(f"""JNIEXPORT jlong JNICALL {JNI}{name}(JNIEnv *env, jclass cls, jint n) {{
    (void)env;
    (void)cls;
    return n < 1 ? 0 : (jlong){symbol}((uint32_t)n);
}}
""")
        g.kt.append(f"    @JvmStatic external fun {name}(n: Int): Long")
    elif m["misc"] == "status_name":
        g.c.append(f"""JNIEXPORT jstring JNICALL {JNI}{name}(JNIEnv *env, jclass cls, jint \
status) {{
    (void)cls;
    return (*env)->NewStringUTF(env, {symbol}((int32_t)status));
}}
""")
        g.kt.append(f"    @JvmStatic external fun {name}(status: Int): String")
    else:
        g.c.append(f"""JNIEXPORT jstring JNICALL {JNI}{name}(JNIEnv *env, jclass cls) {{
    (void)cls;
    return (*env)->NewStringUTF(env, {symbol}());
}}
""")
        g.kt.append(f"    @JvmStatic external fun {name}(): String")


def generate() -> dict[Path, str]:
    """Give the text of each generated file."""
    functions, structs = read_header()
    g = Gen(structs)
    sha = digest(functions, structs)
    offered = []
    for _, symbol, _ in functions:
        m = OFFERED.match(symbol)
        if m:
            offered.append((symbol, m))
        elif not NOT_OFFERED.match(symbol):
            sys.exit(f"gen_jni.py: {symbol} is neither offered nor listed as not offered")
    for symbol, m in offered:
        if m["solver"]:
            solver_fn(g, symbol, m)
        elif m["sys"]:
            system_fn(g, symbol, m)
        else:
            misc_fn(g, symbol, m)
    head = f"""/* DO NOT EDIT: generated by tools/gen_jni.py from capi/include/ricemath_roots.h.
 * Header declarations sha256: {sha}
 * One JNI function for each C function that the Kotlin package offers. */
#include <jni.h>
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_roots.h"
{PREAMBLE}
{g.record_helpers()}
{trampolines()}
"""
    c_text = head + "\n".join(g.c)
    kt_text = f"""// DO NOT EDIT: generated by tools/gen_jni.py from capi/include/ricemath_roots.h.
// Header declarations sha256: {sha}
package com.ricemath.roots.android

/** The JNI entry points. Arrays carry the records of the C header as doubles; see \
tools/gen_jni.py. */
internal object Native {{
    init {{
        System.loadLibrary("ricemath_roots_jni")
    }}

""" + "\n".join(g.kt) + "\n}\n"
    return {C_OUT: c_text, KT_OUT: kt_text}


def main() -> None:
    """Write the generated files, or check them with --check."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true",
                    help="fail when a generated file is not current")
    args = ap.parse_args()
    bad = False
    for path, text in generate().items():
        if args.check:
            old = path.read_text() if path.exists() else ""
            if old != text:
                bad = True
                diff = difflib.unified_diff(
                    old.splitlines(keepends=True), text.splitlines(keepends=True),
                    str(path), "generated", n=1)
                sys.stderr.write("".join(diff)[:2000])
                sys.stderr.write(f"gen_jni.py: {path.relative_to(ROOT)} is not current; "
                                 "run tools/gen_jni.py\n")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
