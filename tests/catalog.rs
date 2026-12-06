//! Checks of the shared test catalog itself: it matches the fixture files, and its
//! derivatives match finite differences of its functions.
//!
//! These checks use the committed base fixtures for the fixed 204-problem catalog
//! (PLAN R8). Oracle `--density` output belongs in a separate directory, as described
//! in tools/oracle/README.md: its extra IDs are outside this catalog contract.

mod common;

use common::catalog;
use common::replay::read_fixture;

#[test]
fn catalog_ids_match_the_f64_fixture() {
    // Keep exact equality: a stress ID such as original.01.00.dense1 is an extra
    // problem, not a numerical tolerance failure or a missing base-catalog row.
    let ids: Vec<String> = catalog().into_iter().map(|p| p.id).collect();
    let rows: Vec<String> = read_fixture("problems.tsv")
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, rows);
}

#[test]
fn f32_fixture_is_a_subset_of_the_catalog() {
    // The subset accounts for the f32 exclusions in PLAN R9. Dense stress rows
    // are outside the base catalog in both precisions.
    let ids: Vec<String> = catalog().into_iter().map(|p| p.id).collect();
    let rows = read_fixture("problems_f32.tsv");
    assert_ne!(rows, <[common::replay::Row; 0]>::default());
    for r in rows {
        assert!(ids.contains(&r.id), "{} is not in the catalog", r.id);
    }
}

#[test]
fn every_bracket_has_a_sign_change_in_f64() {
    for p in catalog() {
        let (fa, fb) = (p.f(p.a), p.f(p.b));
        assert!(fa * fb <= 0.0, "{}: f(a) = {fa}, f(b) = {fb}", p.id);
        if let Some(x0) = p.x0 {
            assert!(p.a <= x0 && x0 <= p.b, "{}: x0 outside the bracket", p.id);
        }
    }
}

#[test]
fn derivatives_match_central_differences() {
    let mut checked = 0;
    for p in catalog().into_iter().filter(|p| p.family.has_derivatives()) {
        for t in [0.3, 0.5, 0.7] {
            let x = p.a + t * (p.b - p.a);
            let h = 1e-6 * x.abs().max(1.0);
            let fd1 = (p.f(x + h) - p.f(x - h)) / (2.0 * h);
            let fd2 = (p.d1(x + h).unwrap() - p.d1(x - h).unwrap()) / (2.0 * h);
            let (d1, d2) = (p.d1(x).unwrap(), p.d2(x).unwrap());
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-5 * b.abs().max(1.0);
            assert!(
                close(fd1, d1),
                "{} at {x}: f' = {d1}, difference {fd1}",
                p.id
            );
            assert!(
                close(fd2, d2),
                "{} at {x}: f'' = {d2}, difference {fd2}",
                p.id
            );
            checked += 1;
        }
    }
    assert!(checked > 400);
}

#[test]
fn fixture_gate_rejects_dense_catalogs_with_matching_manifests() {
    // Given a regenerated dense manifest, the gate must explain the catalog mismatch.
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r##"
import contextlib
import hashlib
import io
from pathlib import Path
import runpy
import tempfile

root = Path.cwd()
checker = runpy.run_path(str(root / "tools/check_fixtures.py"))
main = checker["main"]
with tempfile.TemporaryDirectory(dir=root / "target") as directory:
    sandbox = Path(directory)
    fixtures = sandbox / "tests/fixtures"
    fixtures.mkdir(parents=True)
    manifest = (root / "tests/fixtures/MANIFEST").read_text().splitlines()
    for precision in ("problems.tsv", "problems_f32.tsv"):
        for marker in ("# density: 2", "# density: 10", ".dense1"):
            entries = []
            for line in manifest:
                if line.startswith("#") or not line.strip():
                    continue
                _, rows, rel = line.split(None, 2)
                data = (root / rel).read_bytes()
                if rel == "tests/fixtures/" + precision:
                    if marker.startswith("#"):
                        header, body = data.split(b"\n", 1)
                        data = header + f"\n{marker}\n".encode() + body
                    else:
                        data = data.replace(b"original.01.00\t",
                                            b"original.01.00.dense1\t", 1)
                destination = sandbox / rel
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(data)
                entries.append(f"{hashlib.sha256(data).hexdigest()}  {rows}  {rel}")
            (fixtures / "MANIFEST").write_text("\n".join(entries) + "\n")
            main.__globals__.update(ROOT=sandbox, FIX=fixtures)
            error = io.StringIO()
            with contextlib.redirect_stderr(error):
                try:
                    main()
                except SystemExit as result:
                    assert result.code == 1
                else:
                    raise AssertionError("dense catalog accepted with a matching manifest")
            message = error.getvalue()
            assert precision in message, message
            assert "dense stress output" in message, message
            assert "separate --out directory" in message, message
"##,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given catalog probes, when replayed as function callbacks, then O, X and P hold.
#[test]
fn catalog_probes_replay_function_values() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            assert_eq!(
                case.x0.is_some(),
                case.row.x0.is_some(),
                "fixture start must be preserved"
            );
            Some(ricemath_roots::bisect(
                |x| {
                    if case.problem.family.has_derivatives() {
                        probe.d2(x).0
                    } else {
                        probe.f(x)
                    }
                },
                case.a,
                case.b,
                options,
            ))
        },
        common::replay::bisection_bound,
    );
    assert_eq!(report.rows, 204);
}
