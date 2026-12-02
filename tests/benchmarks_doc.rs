//! Checks the generated benchmark report without running timings.
use std::{fs, path::Path};

#[test]
fn report_has_measured_rows_and_reproduction_details() -> Result<(), Box<dyn core::error::Error>> {
    let report = fs::read_to_string("docs/benchmarks.md")?;
    assert!(report.starts_with("# Benchmarks of the batch API\n"));
    assert!(report.contains("cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\""));
    assert!(report.lines().any(|line| line.starts_with("Machine: ")));
    assert!(report.contains("| solver | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"));
    let rows: Vec<_> = report
        .lines()
        .filter(|line| line.starts_with("| bisect |") || line.starts_with("| chandrupatla |"))
        .collect();
    assert_eq!(rows.len(), 8);
    for solver in ["bisect", "chandrupatla"] {
        for kind in ["f64", "f32"] {
            for lanes in [1000, 100_000] {
                let prefix = format!("| {solver} | {kind} | {lanes} |");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let row = matching.first().ok_or("missing row")?;
                let fields: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(fields.len(), 9);
                for field in fields.iter().skip(4).take(4) {
                    let value: f64 = field.trim_end_matches('x').parse()?;
                    assert!(value.is_finite() && value > 0.0, "{row}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn harness_covers_batch_functions_and_kernel_override() -> Result<(), Box<dyn core::error::Error>> {
    assert!(Path::new("benches/batch.rs").is_file());
    let harness = fs::read_to_string("benches/batch.rs")?;
    for name in [
        "bisect_batch",
        "chandrupatla_batch",
        "RICEMATH_ROOTS_BATCH_KERNEL",
    ] {
        assert!(harness.contains(name), "{name}");
    }
    Ok(())
}
