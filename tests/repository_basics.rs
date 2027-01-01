//! Focused repository metadata and release artifact contracts.

use std::{path::Path, process::Command};

const CRATE_RELEASE: &str = include_str!("../.github/workflows/release.yml");
const C_RELEASE: &str = include_str!("../.github/workflows/c-release.yml");
const WHEELS: &str = include_str!("../.github/workflows/wheels.yml");

#[test]
fn basics_self_test_finds_each_fault() {
    // Given the bad tree, when checked, then missing files, versions, links and action pins fail.
    let output = Command::new("python3")
        .args(["-I", "tools/check_basics.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the basics self-test");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "basics: the self-test is good"
    );
}

#[test]
fn public_releases_have_sboms_and_build_proofs() {
    // Given public release workflows, when read, then artifacts have both proof types and SBOMs.
    for (workflow, job, subject, package, sbom) in [
        (
            CRATE_RELEASE,
            "publish-crate",
            "target/package/*.crate",
            "ricemath-roots",
            "target/ricemath-roots.cdx.json",
        ),
        (
            C_RELEASE,
            "release",
            "\"dist/*.*\"",
            "ricemath-roots-capi",
            "dist/ricemath-roots-capi.cdx.json",
        ),
    ] {
        let (_, release) = workflow
            .split_once(&format!("\n  {job}:\n"))
            .expect("release job");
        assert!(release.contains("      id-token: write\n"));
        assert!(release.contains("      attestations: write\n"));
        assert!(release.contains(&format!("tools/make_sbom.py {package} {sbom}")));
        assert!(release.find("name: Parts list") < release.find("name: Build proof"));
        for title in ["Build proof", "Proof of the parts list"] {
            let (_, step) = release
                .split_once(&format!("      - name: {title}\n"))
                .expect("proof step");
            let step = step.split("      - ").next().expect("step body");
            assert!(step.contains("if: ${{ !github.event.repository.private"));
            assert!(step.contains("uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6"));
            assert!(step.contains(&format!("subject-path: {subject}")));
            if title == "Proof of the parts list" {
                assert!(step.contains(&format!("sbom-path: {sbom}")));
            }
        }
    }
    assert!(CRATE_RELEASE.contains("cargo package --locked --no-verify"));
    assert!(CRATE_RELEASE.contains(
        "obi1kenobi/cargo-semver-checks-action@ca1782ea2c032f531b2c3fc696c447fa4962536d"
    ));
    assert!(C_RELEASE.contains("dist/ricemath-roots-capi.cdx.json --clobber"));
    assert!(WHEELS.contains("tags: [\"py-v*\"]"));
    let (_, publish) = WHEELS
        .split_once("\n  publish:\n")
        .expect("PyPI publish job");
    assert!(publish.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(publish.contains("      name: pypi\n"));
    assert!(publish.contains("pattern: wheels-*"));
}

#[test]
fn sbom_keeps_build_and_transitive_dependencies_but_omits_dev_only() {
    // Given a cyclic graph with build, normal and dev edges, when listed, then only build inputs remain.
    let code = r"
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('sbom', Path('tools/make_sbom.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
def package(name):
    return {'id': name, 'name': name, 'version': '1', 'source': None,
            'license': 'MIT OR Apache-2.0'}
def dep(name, kinds):
    return {'pkg': name, 'dep_kinds': [{'kind': kind} for kind in kinds]}
metadata = {'packages': [package(n) for n in ['root', 'normal', 'build', 'dev', 'both']],
            'resolve': {'nodes': [
                {'id': 'root', 'deps': [dep('normal', [None]), dep('build', ['build']),
                                       dep('dev', ['dev']), dep('both', [None, 'dev'])]},
                {'id': 'normal', 'deps': [dep('build', [None])]},
                {'id': 'build', 'deps': [dep('root', [None])]},
                {'id': 'dev', 'deps': []}, {'id': 'both', 'deps': []}]}}
actual = module.parts_list(metadata, 'root')
assert actual['bomFormat'] == 'CycloneDX'
assert actual['specVersion'] == '1.6'
assert actual['metadata']['component']['name'] == 'root'
assert {p['name'] for p in actual['components']} == {'normal', 'build', 'both'}
refs = {p['bom-ref'] for p in actual['components']} | {'pkg:cargo/root@1'}
assert {d['ref'] for d in actual['dependencies']} == refs
assert all(set(d['dependsOn']) <= refs for d in actual['dependencies'])
assert next(d['dependsOn'] for d in actual['dependencies']
            if d['ref'] == 'pkg:cargo/root@1') == [
                'pkg:cargo/both@1', 'pkg:cargo/build@1', 'pkg:cargo/normal@1']
assert actual == module.parts_list(metadata, 'root')
";
    let output = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
        .expect("check SBOM dependency graph");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn r_page_has_the_shared_language_line_mark_and_footer() {
    // Given the R page, when read, then it has the shared navigation, mark and footer.
    let code = r"
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('pages', Path('tools/check_pages.py'))
pages = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pages)
text = Path('r/README.md').read_text(encoding='utf-8')
assert pages.MARK in text, 'R page mark missing'
assert pages.LANGUAGES in text, 'R page language line differs'
assert pages.FOOTER in text, 'R page footer differs'
";
    let output = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("check the R page layout");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn zenodo_metadata_matches_the_package_and_names_its_author_without_email() {
    // Given the release metadata, when read, then it describes this package without an email.
    let code = r"
import json
import tomllib
from pathlib import Path
package = tomllib.loads(Path('Cargo.toml').read_text(encoding='utf-8'))['package']
text = Path('.zenodo.json').read_text(encoding='utf-8')
metadata = json.loads(text)
assert metadata['title'] == package['name']
assert metadata['version'] == package['version']
assert metadata['license'] == package['license']
assert metadata['keywords'] == package['keywords']
assert metadata['description'] == package['description']
assert metadata['creators'] == [{'name': 'Rice, Kevin J.'}]
assert '@' not in text
assert Path('CITATION.cff').is_file()
";
    let output = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("check the Zenodo metadata");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
