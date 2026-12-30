//! Given the Cargo.toml keywords and wasm/js/package.json,
//! when the npm keywords are read, then every Cargo keyword is among them
//! (the packed-package test in wasm/tests/package.mjs asks for the same list).

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

#[test]
fn given_cargo_keywords_when_npm_keywords_read_then_each_cargo_keyword_is_listed() {
    // Given the Cargo.toml keywords line,
    let cargo = read("Cargo.toml");
    // cargo package rewrites the manifest with a multi-line array, so read up to the closing bracket.
    let start = cargo
        .find("\nkeywords =")
        .or_else(|| cargo.strip_prefix("keywords =").map(|_| 0))
        .expect("Cargo.toml has a keywords line");
    let after = &cargo[start..];
    let array = &after[after.find('[').expect("keywords array start")..];
    let array = &array[..array.find(']').expect("keywords array end")];
    let cargo_keywords: Vec<&str> = array.split('"').skip(1).step_by(2).collect();
    assert_ne!(
        cargo_keywords.len(),
        0,
        "Cargo.toml keywords must not be empty"
    );
    // The unpacked crate has no wasm/ folder: this check belongs to the repository only.
    if !PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("wasm/js/package.json")
        .exists()
    {
        return;
    }
    // when the npm keywords array of wasm/js/package.json is read,
    let package = read("wasm/js/package.json");
    let start = package.find("\"keywords\"").expect("keywords key");
    let rest = &package[start..];
    let npm_block = &rest[..rest.find(']').expect("keywords array end")];
    // then every Cargo keyword is among the npm keywords.
    for k in &cargo_keywords {
        assert!(
            npm_block.contains(&format!("\"{k}\"")),
            "npm keywords must include \"{k}\""
        );
    }
}
