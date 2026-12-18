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

/// Python script of `fixture_gate_rejects_dense_catalogs_with_matching_manifests`.
const DENSE_GATE_SCRIPT: &str = r##"
import contextlib
import hashlib
import io
from pathlib import Path
import runpy
import tempfile

root = Path.cwd()
checker = runpy.run_path(str(root / "tools/check_fixtures.py"))
main = checker["main"]


def source(rel):
    # Synthetic bytes, not the checkout files: a dense run can write its fixtures to a
    # separate --out folder, so tests/fixtures/ of the checkout is not read here.
    if rel.startswith("tests/fixtures/"):
        return (checker["HEADER"] + "synthetic\n" + "id\ta\tb\n"
                + "original.01.00\t0\t1\noriginal.01.01\t0\t1\n").encode()
    return f"# synthetic {rel}\n".encode()


(root / "target").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=root / "target") as directory:
    sandbox = Path(directory)
    fixtures = sandbox / "tests/fixtures"
    fixtures.mkdir(parents=True)
    # Fixed paths, not the path text of MANIFEST: a regenerated manifest can name a
    # separate --out folder that does not exist in this checkout.
    tracked = ("tests/fixtures/problems.tsv", "tests/fixtures/problems_f32.tsv",
               "tools/oracle/problems.py", "tools/oracle/gen_fixtures.py")
    for precision in ("problems.tsv", "problems_f32.tsv"):
        for marker in ("# density: 2", "# density: 10", ".dense1"):
            entries = []
            for rel in tracked:
                data = source(rel)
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
                rows = 0
                if rel.startswith("tests/fixtures/"):
                    body = [t for t in data.decode().splitlines() if not t.startswith("#")]
                    rows = len(body) - 1
                entries.append(f"{hashlib.sha256(data).hexdigest()}  {rows}  {rel}")
            (fixtures / "MANIFEST").write_text("\n".join(entries) + "\n")
            error = io.StringIO()
            with contextlib.redirect_stderr(error):
                try:
                    main(sandbox)
                except SystemExit as result:
                    assert result.code == 1
                else:
                    raise AssertionError("dense catalog accepted with a matching manifest")
            message = error.getvalue()
            assert precision in message, message
            assert "dense stress output" in message, message
            assert "separate --out directory" in message, message
    # Regression: a manifest that names a separate --out folder (the failing input of
    # the dense run) does not stop this check; the gate reports the missing files.
    for rel in tracked:
        (sandbox / rel).unlink()
    (fixtures / "MANIFEST").write_text("".join(
        f"{'0' * 64}  0  target/dense-fixtures/{Path(rel).name}\n" for rel in tracked[:2]))
    error = io.StringIO()
    with contextlib.redirect_stderr(error):
        try:
            main(sandbox)
        except SystemExit as result:
            assert result.code == 1
        else:
            raise AssertionError("manifest with missing files accepted")
    assert "listed in MANIFEST but missing" in error.getvalue(), error.getvalue()
    # Regression: the dense --out files exist and the manifest matches them; the gate
    # still checks them and rejects a manifest that names a folder outside tests/fixtures.
    entries = []
    for rel in tracked:
        data = source(rel)
        name = rel
        rows = 0
        if rel.startswith("tests/fixtures/"):
            header, body = data.split(b"\n", 1)
            data = header + b"\n# density: 10\n" + body
            name = "target/dense-fixtures/" + Path(rel).name
            rows = len([t for t in data.decode().splitlines() if not t.startswith("#")]) - 1
        destination = sandbox / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        entries.append(f"{hashlib.sha256(data).hexdigest()}  {rows}  {name}")
    (fixtures / "MANIFEST").write_text("\n".join(entries) + "\n")
    error = io.StringIO()
    with contextlib.redirect_stderr(error):
        try:
            main(sandbox)
        except SystemExit as result:
            assert result.code == 1
        else:
            raise AssertionError("manifest of a separate --out folder accepted")
    message = error.getvalue()
    assert "outside tests/fixtures" in message, message
    assert "dense stress output" in message, message
"##;

#[test]
fn fixture_gate_rejects_dense_catalogs_with_matching_manifests() {
    // Given a regenerated dense manifest, the gate must explain the catalog mismatch.
    let python_starts = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !python_starts {
        eprintln!("SKIP: python3 is not installed");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", DENSE_GATE_SCRIPT])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given derivative catalog rows, when Halley replays them, then O, X and P hold.
#[test]
fn derivative_probes_replay_the_fixture_routes() {
    let report = common::replay::replay::<f64, _, _>(
        |case, probe, options| {
            if !case.problem.family.has_derivatives() {
                return None;
            }
            let x0 = case.x0?;
            Some(ricemath_roots::halley(
                |x| probe.d2(x),
                case.a,
                case.b,
                x0,
                options,
            ))
        },
        |case| 2 * common::replay::bisection_bound(case) + 1,
    );
    assert!(report.rows > 0);
    assert!(report.skipped > 0);
}
