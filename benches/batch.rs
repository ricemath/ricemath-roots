//! Reproducible batch timings, with correctness checked outside timed regions.
use core::hint::black_box;
use ricemath_roots::{
    Error, Float, Options, Root,
    batch::{batch_kernel, bisect_batch, chandrupatla_batch},
    bisect, chandrupatla,
};
use std::{
    env, fs,
    io::{self, Write},
    process::Command,
    time::Instant,
};

type Failure = Box<dyn core::error::Error>;
type Outcome<T> = Result<Root<T>, Error<T>>;
const OVERRIDE: &str = "RICEMATH_ROOTS_BATCH_KERNEL";
const RERUN: &str = "cargo bench --offline --locked --bench batch --features simd -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const SCALAR_RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| solver | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

fn scalar<T: Float>(interpolate: bool, p: &[T], out: &mut [Outcome<T>]) {
    let options = Options::default();
    for (&p, out) in p.iter().zip(out) {
        let f = |x: T| {
            let square = x * x;
            square * x - p
        };
        *out = if interpolate {
            chandrupatla(f, T::ZERO, T::from_u32(3), &options)
        } else {
            bisect(f, T::ZERO, T::from_u32(3), &options)
        };
    }
}

fn same<T: Float>(a: &Outcome<T>, b: &Outcome<T>) -> bool {
    let bits = |r: &Root<T>| {
        let floats = [r.root, r.value, r.bracket.0, r.bracket.1].map(|v| v.to_f64().to_bits());
        (floats, r.iterations, r.evaluations, r.stop)
    };
    matches!((a, b), (Ok(a), Ok(b)) if bits(a) == bits(b))
}

fn measure<T: Float + ricemath_roots::BatchFloat>(
    interpolate: bool,
    lanes: u32,
    runs: u32,
    batch: bool,
) -> Result<f64, Failure> {
    let n = usize::try_from(lanes)?;
    let p: Vec<_> = (0..lanes)
        .map(|k| {
            let product = T::from_u32(7) * T::from_u32(k);
            T::ONE + product / T::from_u32(lanes)
        })
        .collect();
    let a = vec![T::ZERO; n];
    let b = vec![T::from_u32(3); n];
    let options = Options::default();
    let mut out = vec![Err(Error::InvalidInput { reason: "unset" }); n];
    let mut reference = out.clone();
    scalar(interpolate, &p, &mut reference);
    let solve = |out: &mut [Outcome<T>]| -> Result<(), Failure> {
        if batch {
            let f = |first: usize, xs: &[T], values: &mut [T]| {
                for ((&x, value), &p) in xs.iter().zip(values).zip(p.iter().skip(first)) {
                    let square = x * x;
                    *value = square * x - p;
                }
            };
            if interpolate {
                chandrupatla_batch(f, &a, &b, &options, out)?;
            } else {
                bisect_batch(f, &a, &b, &options, out)?;
            }
        } else {
            scalar(interpolate, &p, out);
        }
        Ok(())
    };
    solve(&mut out)?;
    for (lane, (got, want)) in out.iter().zip(&reference).enumerate() {
        if !same(got, want) {
            return Err(format!(
                "lane {lane}: batch={batch}, interpolate={interpolate}: {got:?} != {want:?}"
            )
            .into());
        }
    }
    let mut times = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        solve(black_box(&mut out))?;
        black_box(&out);
        times.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(lanes));
    }
    times.sort_by(f64::total_cmp);
    Ok(*times.get(times.len() / 2).ok_or("no runs")?)
}

fn measurements(quick: bool, batch: bool) -> Result<Vec<f64>, Failure> {
    let mut values = Vec::new();
    for interpolate in [false, true] {
        for single in [false, true] {
            for lanes in if quick { [100, 1000] } else { [1000, 100_000] } {
                let runs = if quick { 3 } else { 7 };
                values.push(if single {
                    measure::<f32>(interpolate, lanes, runs, batch)?
                } else {
                    measure::<f64>(interpolate, lanes, runs, batch)?
                });
            }
        }
    }
    Ok(values)
}

fn child(quick: bool, force_scalar: bool) -> Result<(String, Vec<f64>), Failure> {
    let mut command = Command::new(env::current_exe()?);
    command.arg("--child");
    if quick {
        command.arg("--quick");
    }
    if force_scalar {
        command.env(OVERRIDE, "scalar");
    } else {
        command.env_remove(OVERRIDE);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "batch child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let text = String::from_utf8(output.stdout)?;
    let mut lines = text.lines();
    let kernel = lines.next().ok_or("missing child kernel")?.to_owned();
    let values: Vec<f64> = lines.map(str::parse).collect::<Result<_, _>>()?;
    if values.len() != 8 || values.iter().any(|x| !x.is_finite() || *x <= 0.0) {
        return Err("invalid child measurements".into());
    }
    if force_scalar && kernel != "scalar" {
        return Err("scalar override failed".into());
    }
    Ok((kernel, values))
}

fn features() -> String {
    let mut features: Vec<&str> = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            features.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            features.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        features.push("neon");
    }
    if features.is_empty() {
        features.push("none");
    }
    features.join(", ")
}

fn report(quick: bool, note: &str) -> Result<String, Failure> {
    let scalar = measurements(quick, false)?;
    let (scalar_kernel, batch_scalar) = child(quick, true)?;
    let (simd_kernel, batch_simd) = child(quick, false)?;
    let mut doc = Vec::new();
    writeln!(
        doc,
        "# Benchmarks of the batch API\n\nRerun:\n\n```sh\n{RERUN}\n```\n\nFor a scalar-only comparison, rerun without the feature:\n\n```sh\n{SCALAR_RERUN}\n```\n"
    )?;
    writeln!(
        doc,
        "Each lane k solves x*x*x - p_k = 0 on [0, 3], with p_k = 1 + 7 * k / lanes, separate multiplies and default options. For each solver, type and lane count, the three ways are scalar loop, batch, scalar kernel, and batch, SIMD kernel. Values are median nanoseconds per lane over {} runs. --quick uses 100 and 1 000 lanes and 3 runs.",
        if quick { 3 } else { 7 }
    )?;
    writeln!(
        doc,
        "\nInputs, output allocation and bit checks are outside timing. Batch ways run in separate child processes, with the scalar override set or removed before kernel selection. SIMD speed-up is batch scalar time divided by batch SIMD time. Scalar loop calls one solver per lane.\n"
    )?;
    writeln!(
        doc,
        "Machine: {}, {} logical CPUs, features: {}, kernel: {}, {}",
        env::consts::ARCH,
        std::thread::available_parallelism()?,
        features(),
        simd_kernel,
        note
    )?;
    writeln!(
        doc,
        "\nBatch child kernels: scalar kernel = {scalar_kernel}; SIMD kernel = {simd_kernel}.\n\n{HEADER}\n|---|---|---:|---:|---:|---:|---:|"
    )?;
    let mut slower = Vec::new();
    let timings = scalar.iter().zip(&batch_scalar).zip(&batch_simd);
    for (index, ((scalar, base), simd)) in timings.enumerate() {
        let solver = if index < 4 { "bisect" } else { "chandrupatla" };
        let kind = if index % 4 < 2 { "f64" } else { "f32" };
        let lanes = if quick { [100, 1000] } else { [1000, 100_000] };
        let lanes = lanes.get(index % 2).ok_or("missing lane count")?;
        writeln!(
            doc,
            "| {solver} | {kind} | {lanes} | {scalar:.3} | {base:.3} | {simd:.3} | {:.3}x |",
            base / simd
        )?;
        if simd > base {
            slower.push(format!("{solver} {kind} ({lanes} lanes)"));
        }
    }
    if !slower.is_empty() {
        writeln!(
            doc,
            "\nThe SIMD kernel is slower than the scalar kernel for: {}.",
            slower.join(", ")
        )?;
    }
    if simd_kernel == "scalar" {
        writeln!(
            doc,
            "\nNo SIMD kernel was available; the SIMD column measures the scalar fallback."
        )?;
    }
    writeln!(
        doc,
        "\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar solver bit for bit on every target. The harness checks all result fields before timing and exits with the lane index on a mismatch."
    )?;
    Ok(String::from_utf8(doc)?)
}

fn main() -> Result<(), Failure> {
    let mut quick = false;
    let mut is_child = false;
    let mut path = None;
    let mut note = String::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => quick = true,
            "--child" => is_child = true,
            "--write" => path = Some(args.next().ok_or("--write needs a path")?),
            "--note" => note = args.next().ok_or("--note needs text")?,
            "--bench" => {}
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let mut stdout = io::stdout().lock();
    if is_child {
        writeln!(stdout, "{}", batch_kernel())?;
        for value in measurements(quick, true)? {
            writeln!(stdout, "{value}")?;
        }
    } else {
        if quick && path.is_some() {
            return Err("--write requires full measurements".into());
        }
        let doc = report(quick, &note)?;
        if let Some(path) = path {
            fs::write(path, &doc)?;
        }
        writeln!(stdout, "{doc}")?;
    }
    Ok(())
}
