//! Tests of the repository itself: the names of the language bindings (C header, wasm, Go, Python)
//! read from files outside the crate package. Cargo.toml `include` leaves this file out;
//! `tools/gate.sh` still runs it.

/// Reads a file of a binding, relative to the repository root.
fn binding_file(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// The 9 solver names of the bindings, in the snake case of C and Python.
const SOLVERS: [&str; 9] = [
    "bisect",
    "brent",
    "toms748",
    "chandrupatla",
    "itp",
    "ridders",
    "newton",
    "halley",
    "expand_bracket",
];

/// Names in `text` that start with `prefix` and end before a char that is not a word char.
fn names_after(text: &str, prefix: &str) -> std::collections::BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix(prefix))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|n| !n.is_empty())
        .collect()
}

/// The names of D5 that are not in `have`.
fn missing<'a>(want: &[&'a str], have: &std::collections::BTreeSet<String>) -> Vec<&'a str> {
    want.iter()
        .copied()
        .filter(|n| !have.contains(*n))
        .collect()
}

#[test]
fn c_header_has_the_40_functions_of_d5_1() {
    // D5.1: given the C header, when its function names are read, then they are the 40 of D5.1.
    let h = binding_file("capi/include/ricemath_roots.h");
    let mut have = names_after(&h, "int32_t rm_roots_");
    have.extend(names_after(&h, "const char *rm_roots_"));
    have.extend(names_after(&h, "rm_roots_options rm_roots_"));
    let mut want = Vec::new();
    for s in SOLVERS {
        for t in ["", "_f32"] {
            want.push(format!("{s}{t}"));
            want.push(format!("{s}_detail{t}"));
        }
    }
    for n in [
        "options_default",
        "options_default_f32",
        "status_name",
        "version",
    ] {
        want.push(n.to_string());
    }
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
    assert_eq!(want.len(), 40);
}

#[test]
fn wasm_types_list_the_solvers_of_d5_5() {
    // D5.5: given wasm/js/roots.d.ts, when the Solvers keys are read, then they are the 10 of D5.5.
    let d = binding_file("wasm/js/roots.d.ts");
    let start = d
        .find("export interface Solvers {")
        .expect("Solvers interface");
    let body = &d[start..start + d[start..].find('}').expect("end of Solvers")];
    let have = names_after(body, "  ");
    let want = [
        "defaults",
        "bisect",
        "brent",
        "toms748",
        "chandrupatla",
        "itp",
        "ridders",
        "newton",
        "halley",
        "expandBracket",
    ];
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
    assert_eq!(have.len(), want.len());
    assert!(d.contains("  version: string;"));
    assert!(d.contains("export declare function load("));
    assert!(d.contains("  f64: Solvers;") && d.contains("  f32: Solvers;"));
}

#[test]
fn go_packages_have_the_names_of_d5_8_and_d5_11() {
    // D5.8, D5.11: given go/*.go and go/cgo/rootscgo.go, when the exported names are read, then
    // each name of D5.8 and the 18 functions of D5.11 are there, and go.mod has no require.
    let files = [
        "roots.go",
        "bisect.go",
        "brent.go",
        "toms748.go",
        "chandrupatla.go",
        "itp.go",
        "ridders.go",
        "newton.go",
        "bracket.go",
        "errors.go",
    ];
    let mut have = std::collections::BTreeSet::new();
    for f in files {
        let text = binding_file(&format!("go/{f}"));
        have.extend(names_after(&text, "func "));
        have.extend(names_after(&text, "type "));
    }
    let go = [
        "Bisect",
        "Brent",
        "TOMS748",
        "Chandrupatla",
        "ITP",
        "Ridders",
        "Newton",
        "Halley",
        "ExpandBracket",
        "DefaultOptions",
        "Float",
        "Options",
        "Stop",
        "Root",
        "Bracket",
        "NoSignChangeError",
        "NonFiniteValueError",
        "InvalidInputError",
        "IterationLimitError",
    ];
    assert_eq!(missing(&go, &have), Vec::<&str>::new());
    assert!(!binding_file("go/go.mod").contains("require"));
    let cgo = names_after(&binding_file("go/cgo/rootscgo.go"), "func ");
    let mut want: Vec<String> = go[..9].iter().map(|n| (*n).to_string()).collect();
    want.extend(go[..9].iter().map(|n| format!("{n}F32")));
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(missing(&want, &cgo), Vec::<&str>::new());
    assert_eq!(want.len(), 18);
}

/// The 24 names of D5.12 (functions with `_f32`, `default_options(_f32)` and the 4 types).
fn python_names() -> Vec<String> {
    let mut want = Vec::new();
    for s in SOLVERS.iter().chain(&["default_options"]) {
        want.push((*s).to_string());
        want.push(format!("{s}_f32"));
    }
    for n in ["Options", "Root", "Bracket", "Stop"] {
        want.push(n.to_string());
    }
    want
}

#[test]
fn python_ctypes_exports_the_names_of_d5_12_and_d5_13() {
    // D5.12, D5.13: given python/pyrmathroots, when `__all__` and the stub are read, then each name
    // of D5.12 and each error class of D5.13 is exported and declared.
    let init = binding_file("python/pyrmathroots/__init__.py");
    let all = &init[init.find("__all__ = [").expect("__all__")..];
    let all = &all[..all.find(']').expect("end of __all__")];
    let have: std::collections::BTreeSet<String> = all
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect();
    let stub = binding_file("python/pyrmathroots/__init__.pyi");
    let mut declared = names_after(&stub, "def ");
    declared.extend(names_after(&stub, "class "));
    let mut want = python_names();
    want.extend(
        [
            "RootsError",
            "NoSignChangeError",
            "NonFiniteValueError",
            "InvalidInputError",
            "IterationLimitError",
            "LibraryNotFoundError",
        ]
        .map(str::to_string),
    );
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(want.len(), 30);
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
    assert_eq!(missing(&want, &declared), Vec::<&str>::new());
}

#[test]
fn pyo3_stub_declares_the_names_of_d5_14() {
    // D5.14: given python/pyrmathroots/_native_pyo3.pyi, when its names are read, then the 24 names
    // of D5.12, the 5 batch names and the 4 error classes are declared.
    let stub = binding_file("python/pyrmathroots/_native_pyo3.pyi");
    let mut have = names_after(&stub, "def ");
    have.extend(names_after(&stub, "class "));
    let mut want = python_names();
    want.extend(
        [
            "bisect_batch",
            "bisect_batch_f32",
            "chandrupatla_batch",
            "chandrupatla_batch_f32",
            "batch_kernel",
            "LengthMismatchError",
            "RootsError",
            "NoSignChangeError",
            "NonFiniteValueError",
            "InvalidInputError",
            "IterationLimitError",
        ]
        .map(str::to_string),
    );
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    assert_eq!(missing(&want, &have), Vec::<&str>::new());
}

#[test]
fn wasm_catalog_exports_are_feature_gated() {
    // D5.7: given wasm/src/lib.rs, when each `rm_roots_wasm_catalog_` export is read, then a
    // `#[cfg(feature = "catalog")]` line comes before it, so the release build has none.
    let src = binding_file("wasm/src/lib.rs");
    let lines: Vec<&str> = src.lines().collect();
    let mut seen = 0;
    for (i, l) in lines.iter().enumerate() {
        if l.contains("fn rm_roots_wasm_catalog_") {
            seen += 1;
            let before = lines[i.saturating_sub(3)..i].join("\n");
            assert!(before.contains("#[cfg(feature = \"catalog\")]"), "{l}");
        }
    }
    assert!(seen > 0);
}
