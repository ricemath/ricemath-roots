//! Test of the repository itself: it runs `tools/check_fixtures.py` with python3, which is not in
//! the crate package. Cargo.toml `include` leaves this file out; `tools/gate.sh` still runs it.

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
        .is_ok_and(|o| o.status.success());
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
