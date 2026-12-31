// Console tests of RiceMath.Roots. Exit code 0 when all pass, 1 on any failure.
// Usage: dotnet RiceMath.Roots.Tests.dll <catalog_results.tsv> <header> <README> <library built with the catalog feature> [catalog-only]

using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using RiceMath.Roots;

if (args.Length > 0 && args[0] == "--loader-probe")
{
    try
    {
        _ = Roots.Version();
        return 2;
    }
    catch (DllNotFoundException e)
    {
        Console.WriteLine(e.Message);
        return 0;
    }
}

int failures = 0;
void Check(bool ok, string what)
{
    if (!ok)
    {
        failures++;
        Console.Error.WriteLine("FAIL: " + what);
    }
}

void Run(string name, Action test)
{
    try
    {
        test();
        Console.WriteLine("ok " + name);
    }
    catch (Exception e)
    {
        failures++;
        Console.Error.WriteLine($"FAIL: {name}: {e}");
    }
}

string catalogPath = args.Length > 0 ? args[0] : "target/python/catalog_results.tsv";
string headerPath = args.Length > 1 ? args[1] : "capi/include/ricemath_roots.h";
string readmePath = args.Length > 2 ? args[2] : "csharp/README.md";
// A fifth argument "catalog-only" gives the catalog library for the callback functions alone;
// the binding itself then loads the C library from the package (no library variable).
bool catalogOnly = args.Length > 4 && args[4] == "catalog-only";
if (args.Length > 3 && !catalogOnly)
{
    Environment.SetEnvironmentVariable("RICEMATH_ROOTS_LIB", args[3]);
}

string libPath = args.Length > 3 ? args[3] : Environment.GetEnvironmentVariable("RICEMATH_ROOTS_LIB") ?? string.Empty;
string fixtures = Path.Combine(Path.GetDirectoryName(headerPath)!, "..", "..", "tests", "fixtures");
var library = NativeLibrary.Load(libPath);
IntPtr fd2Pointer = NativeLibrary.GetExport(library, "rm_roots_catalog_fd2");

unsafe (double Value, double D1, double D2) Evaluate(int index, double x)
{
    double v = 0, d1 = 0, d2 = 0;
    int ctx = index;
    ((delegate* unmanaged[Cdecl]<double, void*, double*, double*, double*, void>)fd2Pointer)(x, &ctx, &v, &d1, &d2);
    return (v, d1, d2);
}

double Parse(string s) => double.Parse(s, CultureInfo.InvariantCulture);

Run("header coverage", () =>
{
    string header = File.ReadAllText(headerPath);
    string readme = File.ReadAllText(readmePath);
    var methods = typeof(Roots).GetMethods(BindingFlags.Public | BindingFlags.Static);
    int count = 0;
    foreach (Match m in Regex.Matches(header, @"^(?:const char \*|int32_t )(rm_roots_\w+)\(", RegexOptions.Multiline))
    {
        string c = m.Groups[1].Value;
        count++;
        bool single = c.EndsWith("_f32", StringComparison.Ordinal);
        string core = c["rm_roots_".Length..];
        if (single)
        {
            core = core[..^4];
        }

        if (core.EndsWith("_detail", StringComparison.Ordinal))
        {
            core = core[..^7];
        }

        string name = string.Concat(core.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
        bool optionsDefault = core.EndsWith("options_default", StringComparison.Ordinal);
        if (single && optionsDefault)
        {
            name += "F32";
        }

        bool found = methods.Any(x => x.Name == name
            && (!single || optionsDefault
                || x.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType.ToString().Contains("Single"))));
        bool listed = Regex.IsMatch(readme, @"^Not in C#:.*\b" + c + @"\b", RegexOptions.Multiline);
        Check(found || listed, $"{c} has no method {name} and no reason in the README");
    }

    Check(count == 46 - 6 || count > 30, "header function count " + count);
});

Run("replay of the fixtures and the C catalog", () =>
{
    var index = new Dictionary<string, int>();
    var catalog = File.ReadAllLines(catalogPath);
    foreach (var line in catalog)
    {
        var f = line.Split('\t');
        if (f[0] == "P")
        {
            index[f[2]] = int.Parse(f[1], CultureInfo.InvariantCulture);
        }
    }

    Check(index.Count == 204, "catalog size " + index.Count);
    int solves = 0, rows = 0;
    foreach (bool single in new[] { false, true })
    {
        string file = Path.Combine(fixtures, single ? "problems_f32.tsv" : "problems.tsv");
        foreach (var line in File.ReadAllLines(file))
        {
            if (line.StartsWith('#') || line.StartsWith("id\t", StringComparison.Ordinal))
            {
                continue;
            }

            var row = line.Split('\t');
            int idx = index[row[0]];
            double a = Parse(row[3]), b = Parse(row[4]);
            double root = Parse(row[6]), h = Parse(row[10]);
            var names = new[] { "Bisect", "Brent", "Toms748", "Chandrupatla", "Itp", "Ridders", "Newton", "Halley" };
            foreach (var method in names)
            {
                bool derivative = method is "Newton" or "Halley";
                double x0 = 0;
                if (derivative)
                {
                    if (row[5] == "-")
                    {
                        continue;
                    }

                    x0 = Parse(row[5]);
                    if (!double.IsFinite(Evaluate(idx, x0).D1))
                    {
                        continue;
                    }
                }

                double x, v, lo, hi;
                StopReason stop;
                uint evaluations;
                if (single)
                {
                    Func<float, float> f = t => (float)Evaluate(idx, t).Value;
                    ResultF32 r = method switch
                    {
                        "Bisect" => Roots.Bisect(f, (float)a, (float)b),
                        "Brent" => Roots.Brent(f, (float)a, (float)b),
                        "Toms748" => Roots.Toms748(f, (float)a, (float)b),
                        "Chandrupatla" => Roots.Chandrupatla(f, (float)a, (float)b),
                        "Itp" => Roots.Itp(f, (float)a, (float)b),
                        "Ridders" => Roots.Ridders(f, (float)a, (float)b),
                        "Newton" => Roots.Newton(t => { var d = Evaluate(idx, t); return ((float)d.Value, (float)d.D1); }, (float)a, (float)b, (float)x0),
                        _ => Roots.Halley(t => { var d = Evaluate(idx, t); return ((float)d.Value, (float)d.D1, (float)d.D2); }, (float)a, (float)b, (float)x0),
                    };
                    (x, v, lo, hi, stop, evaluations) = (r.Root, r.Value, r.Lo, r.Hi, r.Stop, r.Evaluations);
                }
                else
                {
                    Func<double, double> f = t => Evaluate(idx, t).Value;
                    Result r = method switch
                    {
                        "Bisect" => Roots.Bisect(f, a, b),
                        "Brent" => Roots.Brent(f, a, b),
                        "Toms748" => Roots.Toms748(f, a, b),
                        "Chandrupatla" => Roots.Chandrupatla(f, a, b),
                        "Itp" => Roots.Itp(f, a, b),
                        "Ridders" => Roots.Ridders(f, a, b),
                        "Newton" => Roots.Newton(t => { var d = Evaluate(idx, t); return (d.Value, d.D1); }, a, b, x0),
                        _ => Roots.Halley(t => Evaluate(idx, t), a, b, x0),
                    };
                    (x, v, lo, hi, stop, evaluations) = (r.Root, r.Value, r.Lo, r.Hi, r.Stop, r.Evaluations);
                }

                string ctx = $"{row[0]} {method} {(single ? "f32" : "f64")}";
                Check(double.IsFinite(x) && lo <= x && x <= hi, ctx + " bracket");
                double expected = Evaluate(idx, x).Value;
                if (single)
                {
                    expected = (float)expected;
                }

                Check(BitConverter.DoubleToInt64Bits(v) == BitConverter.DoubleToInt64Bits(expected), ctx + " value");
                double width = stop == StopReason.ExactZero ? 0 : hi - lo;
                double slack = 2 * (single ? (double)MathF.BitIncrement(MathF.Abs((float)root)) - MathF.Abs((float)root) : Math.BitIncrement(Math.Abs(root)) - Math.Abs(root));
                Check(Math.Abs(x - root) <= width + h + slack, ctx + " oracle");
                Check(evaluations > 0, ctx + " counts");
                solves++;
            }

            rows++;
        }
    }

    Check(rows == 397 && solves > 2400, $"replay completeness {rows} {solves}");

    int expansions = 0;
    foreach (var line in catalog)
    {
        var f = line.Split('\t');
        if (f[0] != "E")
        {
            continue;
        }

        bool single = f[1] == "f32";
        int idx = int.Parse(f[2], CultureInfo.InvariantCulture);
        int status = int.Parse(f[5], CultureInfo.InvariantCulture);
        double FromBits(string s) => single
            ? BitConverter.UInt32BitsToSingle(uint.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
            : BitConverter.UInt64BitsToDouble(ulong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture));
        double a = FromBits(f[3]), b = FromBits(f[4]);
        try
        {
            double[] got;
            uint ev;
            if (single)
            {
                var r = Roots.ExpandBracket(t => (float)Evaluate(idx, t).Value, (float)a, (float)b, 2f, 60);
                got = [r.Lo, r.Hi, r.FLo, r.FHi];
                ev = r.Evaluations;
            }
            else
            {
                var r = Roots.ExpandBracket(t => Evaluate(idx, t).Value, a, b, 2d, 60);
                got = [r.Lo, r.Hi, r.FLo, r.FHi];
                ev = r.Evaluations;
            }

            Check(status == 0, "unexpected expansion success " + idx);
            for (int j = 0; j < 4; j++)
            {
                double want = FromBits(f[6 + j]);
                Check(BitConverter.DoubleToInt64Bits(got[j]) == BitConverter.DoubleToInt64Bits(want), $"expansion bits {idx} {j}");
            }

            Check(ev == uint.Parse(f[10], CultureInfo.InvariantCulture), "expansion evaluations " + idx);
        }
        catch (RootsException e)
        {
            Check((int)e.Kind == status, $"expansion error {idx}: {e.Kind}");
        }

        expansions++;
    }

    Check(expansions == 408, "expansion coverage " + expansions);
    Console.WriteLine($"replay: {rows} rows, {solves} solves, {expansions} expansions");
});

Run("errors carry kind and fields", () =>
{
    var e = Assert.Throws<RootsException>(() => Roots.Brent(x => x * x + 1, -1.0, 1.0));
    Check(e.Kind == ErrorKind.NoSignChange, "kind " + e.Kind);
    Check(e.Lo == -1 && e.Hi == 1 && e.FLo == 2 && e.FHi == 2, "bracket fields");
    Check(e.Message.Contains("NoSignChange", StringComparison.Ordinal), "message");
    var bad = Assert.Throws<RootsException>(() => Roots.Bisect(x => x, 1.0, -1.0, new Options(-1, 0, 10)));
    Check(bad.Kind == ErrorKind.InvalidInput && bad.Reason.Length > 0, $"invalid input {bad.Kind} '{bad.Reason}'");
    var nan = Assert.Throws<RootsException>(() => Roots.Brent(x => double.NaN, 0.0, 1.0));
    Check(nan.Kind == ErrorKind.NonFiniteValue, "nonfinite " + nan.Kind);
    var limit = Assert.Throws<RootsException>(() => Roots.Bisect(x => x - 0.3, 0.0, 1.0, new Options(0, 0, 2)));
    Check(limit.Kind == ErrorKind.IterationLimit && double.IsFinite(limit.X), "iteration limit " + limit.Kind);
    var f32 = Assert.Throws<RootsException>(() => Roots.Brent(x => x * x + 1, -1f, 1f));
    Check(f32.Kind == ErrorKind.NoSignChange, "f32 kind");
    Check(Roots.StatusName(ErrorKind.NoSignChange).Length > 0 && Roots.Version().Length > 0, "names");
    Check(Roots.OptionsDefault().MaxIter > 0 && Roots.OptionsDefaultF32().MaxIter > 0, "default options");
});

Run("callback exception crosses back unchanged", () =>
{
    var boom = new InvalidOperationException("boom");
    int calls = 0;
    var caught = Assert.Throws<InvalidOperationException>(() => Roots.Brent(x =>
    {
        calls++;
        throw boom;
    }, 0.0, 1.0));
    Check(ReferenceEquals(caught, boom) && calls == 1, $"same exception, {calls} calls");
    var d = Assert.Throws<InvalidOperationException>(() => Roots.Newton(x => throw boom, 0.0, 1.0, 0.5));
    Check(ReferenceEquals(d, boom), "newton exception");
    var h = Assert.Throws<InvalidOperationException>(() => Roots.Halley(x => throw boom, 0f, 1f, 0.5f));
    Check(ReferenceEquals(h, boom), "halley f32 exception");
    Check(Roots.Brent(x => x - 0.25, 0.0, 1.0).Root == 0.25, "library works after a failure");
});

Run("real root count and isolation replay", () =>
{
    string tsv = Path.Combine(Path.GetDirectoryName(headerPath)!, "..", "..", "tests", "fixtures_sturm", "sturm.tsv");
    var rows = File.ReadAllLines(tsv).Where(l => !l.StartsWith('#')).Skip(1);
    int exact = 0;
    foreach (var line in rows)
    {
        var f = line.Split('\t');
        long[] c = f[2].Split(',').Select(x => long.Parse(x, CultureInfo.InvariantCulture)).ToArray();
        int count = int.Parse(f[3], CultureInfo.InvariantCulture);
        double[] want = f[4].Split(';', StringSplitOptions.RemoveEmptyEntries).Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
        try
        {
            Check(Roots.CountRealRoots(c) == count, f[0] + " count");
            exact++;
        }
        catch (RootsException e)
        {
            Check(e.Kind == ErrorKind.Overflow, f[0] + " count error " + e.Kind);
        }

        foreach (var part in f[5].Split(';'))
        {
            var sp = part.Split(':');
            var ends = sp[0].Split(',').Select(x => x.Split('/').Select(y => long.Parse(y, CultureInfo.InvariantCulture)).ToArray()).ToArray();
            try
            {
                Check(Roots.CountRealRootsIn(c, ends[0][0], ends[0][1], ends[1][0], ends[1][1]) == int.Parse(sp[1], CultureInfo.InvariantCulture), f[0] + " in");
            }
            catch (RootsException e)
            {
                Check(e.Kind == ErrorKind.Overflow, f[0] + " in error " + e.Kind);
            }
        }

        try
        {
            var got = Roots.RealRoots(c);
            Check(got.Length == want.Length, f[0] + " root count");
            for (int i = 0; i < Math.Min(got.Length, want.Length); i++)
            {
                Check(Math.Abs(got[i].Root - want[i]) <= 1e-6 * Math.Max(Math.Abs(want[i]), 1.0), f[0] + " root");
            }
        }
        catch (RootsException e)
        {
            Check(e.Kind == ErrorKind.Overflow, f[0] + " roots error " + e.Kind);
        }
    }

    Check(exact >= 80, "exact rows " + exact);
    long[] cubic = [1, -3, 0, 1];
    Check(Roots.CountRealRoots(cubic) == 3, "cubic");
    Check(Roots.CountPositiveRoots(cubic) == 2 && Roots.CountNegativeRoots(cubic) == 1, "signs");
    Check(Roots.SignChanges(cubic) == 2, "sign changes");
    Check(Roots.HasMultipleRoot([2, -3, 0, 1]), "multiple");
    Check(Roots.RootBound(cubic) == 4.0, "bound");
    Check(Roots.CountRealRootsRational([-1, 0, 1], [4, 1, 1]) == 2, "rational");
    Check(Roots.CountRealRootsInRational([-1, 0, 1], [4, 1, 1], 0, 1, 1, 1) == 1, "rational in");
    var ivs = Roots.IsolateRealRoots(cubic);
    Check(ivs.Length == 3, "isolate");
    Check(Math.Abs(Roots.RefineRealRoots(cubic, ivs, 1e-12)[0].Root + 1.879385241571817) < 1e-9, "refine");
});

Run("real root count invalid input", () =>
{
    var e = Assert.Throws<RootsException>(() => Roots.CountRealRoots(new long[33]));
    Check(e.Kind == ErrorKind.InvalidInput, "too long " + e.Kind);
    e = Assert.Throws<RootsException>(() => Roots.IsolateRealRoots([]));
    Check(e.Kind == ErrorKind.InvalidInput, "empty " + e.Kind);
});

Run("four threads", () =>
{
    var results = new double[4];
    var threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
    {
        double sum = 0;
        for (int n = 0; n < 500; n++)
        {
            sum += Roots.Brent(x => x * x - (i + 2), 0.0, 4.0).Root;
        }

        results[i] = sum / 500;
    })).ToArray();
    foreach (var t in threads)
    {
        t.Start();
    }

    foreach (var t in threads)
    {
        t.Join();
    }

    for (int i = 0; i < 4; i++)
    {
        Check(Math.Abs(results[i] - Math.Sqrt(i + 2)) < 1e-9, $"thread {i}: {results[i]}");
    }
});

Run("loader message names the variable and the file", () =>
{
    var info = new ProcessStartInfo(Environment.ProcessPath!)
    {
        RedirectStandardOutput = true,
    };
    info.ArgumentList.Add(Assembly.GetExecutingAssembly().Location);
    info.ArgumentList.Add("--loader-probe");
    info.Environment["RICEMATH_ROOTS_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-ricemath-library");
    using var p = Process.Start(info)!;
    string output = p.StandardOutput.ReadToEnd();
    p.WaitForExit();
    Check(p.ExitCode == 0, "probe exit " + p.ExitCode);
    string expectedFile = OperatingSystem.IsWindows() ? "ricemath_roots_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_roots_capi.dylib"
        : "libricemath_roots_capi.so";
    Check(output.Contains("RICEMATH_ROOTS_LIB", StringComparison.Ordinal) && output.Contains(expectedFile, StringComparison.Ordinal), "message: " + output);
});

Run("polynomial roots replay and invalid input", () =>
{
    string path = Path.Combine(Path.GetDirectoryName(headerPath)!, "..", "..", "tests", "fixtures_polynomial", "polynomial_roots.tsv");
    var lines = File.ReadAllLines(path).Where(l => !l.StartsWith('#')).Skip(1).Where(l => l.Length > 0).ToArray();
    Check(lines.Length > 10, "polynomial fixture rows " + lines.Length);
    foreach (string line in lines)
    {
        string[] f = line.Split('\t');
        double[] c = f[3].Split(',').Select(Parse).ToArray();
        var want = f[4].Split(';').Select(x => x.Split(':')).Select(x => new System.Numerics.Complex(Parse(x[0]), Parse(x[1]))).ToArray();
        double[] kappa = f[5].Split(';').Select(Parse).ToArray();
        int[] mult = f[6].Split(';').Select(int.Parse).ToArray();
        var got = Roots.Polynomial(c).ToList();
        int n = c.Length - 1;
        for (int k = 0; k < want.Length; k++)
        {
            double tol = 16.0 * Math.Pow(4.0 * n * 2.220446049250313e-16 * kappa[k], 1.0 / mult[k])
                + 4.0 * 2.220446049250313e-16 * want[k].Magnitude;
            int best = 0;
            for (int j = 1; j < got.Count; j++)
            {
                if ((got[j] - want[k]).Magnitude < (got[best] - want[k]).Magnitude)
                {
                    best = j;
                }
            }

            Check((got[best] - want[k]).Magnitude <= tol, $"{f[0]} root {k}");
            got.RemoveAt(best);
        }
    }

    var q = Roots.Quadratic(1.0, -3.0, 2.0).Select(z => z.Real).OrderBy(x => x).ToArray();
    Check(Math.Abs(q[0] - 1) < 1e-12 && Math.Abs(q[1] - 2) < 1e-12, "quadratic");
    Check(Roots.Cubic(1.0, -6.0, 11.0, -6.0).Length == 3, "cubic");
    var r = Roots.Polynomial([-2.0, 0.0, 1.0]);
    Check(Roots.PolynomialErrors([-2.0, 0.0, 1.0], r).All(x => x >= 0), "errors");
    var rf = Roots.Polynomial([-2.0f, 0.0f, 1.0f]);
    Check(rf.Length == 2 && Roots.PolynomialErrors([-2.0f, 0.0f, 1.0f], rf).Length == 2, "f32");
    Check(Roots.PolynomialWorkLen(2) > 0, "work len");
    Assert.Throws<RootsException>(() => Roots.Quadratic(0.0, 1.0, 1.0));
    Assert.Throws<RootsException>(() => Roots.Polynomial([double.NaN, 1.0]));
});

Run("systems of equations", () =>
{
    string tsv = Path.Combine(Path.GetDirectoryName(Path.GetFullPath(headerPath))!, "..", "..", "tests", "systems_data", "systems.tsv");
    double[] Col(string name, int col) =>
        File.ReadLines(tsv).Select(l => l.Split('\t')).First(c => c[0] == name)[col]
            .Split(';', StringSplitOptions.RemoveEmptyEntries).Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    bool Rosen(ReadOnlySpan<double> x, Span<double> o)
    {
        o[0] = 10 * (x[1] - x[0] * x[0]);
        o[1] = 1 - x[0];
        return true;
    }

    bool RosenJac(ReadOnlySpan<double> x, Span<double> o)
    {
        o[0] = -20 * x[0];
        o[1] = 10;
        o[2] = -1;
        o[3] = 0;
        return true;
    }

    var root = Col("rosenbrock", 4);
    var start = Col("rosenbrock", 2);
    var plain = Roots.SolveSystem(Rosen, start);
    var withJac = Roots.SolveSystemWithJacobian(Rosen, RosenJac, start);
    Check(plain.X.Zip(root).All(p => Math.Abs(p.First - p.Second) < 1e-9), "rosenbrock root");
    Check(withJac.X.Zip(root).All(p => Math.Abs(p.First - p.Second) < 1e-9) && withJac.JacobianEvaluations > 0, "rosenbrock jacobian root");
    var c64 = Col("circle_hyperbola", 4);
    var c32 = Roots.SolveSystem(
        (x, o) =>
        {
            o[0] = x[0] * x[0] + x[1] * x[1] - 4f;
            o[1] = x[0] * x[1] - 1f;
            return true;
        },
        Col("circle_hyperbola", 2).Select(v => (float)v).ToArray());
    Check(c32.X.Zip(c64).All(p => Math.Abs(p.First - p.Second) < 1e-3), "circle f32 root");
    var refused = Assert.Throws<RootsException>(() => Roots.SolveSystem((_, _) => false, [1.0, 1.0]));
    Check(refused.Kind == ErrorKind.InvalidInput, "refused point kind " + refused.Kind);
    Check(Assert.Throws<RootsException>(() => Roots.SolveSystem(Rosen, [])).Kind == ErrorKind.InvalidInput, "n = 0");
    Assert.Throws<ArithmeticException>(() => Roots.SolveSystem((_, _) => throw new ArithmeticException("callback"), [1.0, 1.0]));
});

Console.WriteLine(failures == 0 ? "C# tests passed" : $"C# tests failed: {failures}");
return failures == 0 ? 0 : 1;

internal static class Assert
{
    internal static T Throws<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(T).Name);
    }
}
