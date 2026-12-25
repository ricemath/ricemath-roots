// Systems of nonlinear equations over the C library: P/Invoke declarations, types and the API.
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.Roots;

/// <summary>Why a system run ended without an error.</summary>
public enum SystemStop
{
    /// <summary>The largest residual is at or below FTol.</summary>
    Residual = 1,

    /// <summary>The step is at or below XTol and the residual is small.</summary>
    Step = 2,

    /// <summary>No progress: the point may be a local minimum of the residual and no root.</summary>
    NoProgress = 3,

    /// <summary>The limit of calls of the function was reached.</summary>
    EvaluationLimit = 4,
}

/// <summary>Options of the double system solvers. Scale and Step are null or hold n values above 0.</summary>
public readonly record struct SystemOptions(double FTol, double XTol, uint MaxEvals, double[]? Scale = null, double[]? Step = null);

/// <summary>Options of the float system solvers.</summary>
public readonly record struct SystemOptionsF32(float FTol, float XTol, uint MaxEvals, float[]? Scale = null, float[]? Step = null);

/// <summary>The root X, the residual F there, and the counters of a double run.</summary>
public readonly record struct SystemRoot(
    double[] X, double[] F, SystemStop Stop, double Residual, double Condition, uint Iterations, uint Evaluations, uint JacobianEvaluations);

/// <summary>The root X, the residual F there, and the counters of a float run.</summary>
public readonly record struct SystemRootF32(
    float[] X, float[] F, SystemStop Stop, float Residual, float Condition, uint Iterations, uint Evaluations, uint JacobianEvaluations);

/// <summary>A system function: reads x, writes the n residuals (or the row-major n*n Jacobian) to output; returns false to refuse the point.</summary>
public delegate bool SystemFunction(ReadOnlySpan<double> x, Span<double> output);

/// <summary>The float form of <see cref="SystemFunction"/>.</summary>
public delegate bool SystemFunctionF32(ReadOnlySpan<float> x, Span<float> output);

internal static unsafe partial class Native
{
    [StructLayout(LayoutKind.Sequential)]
    internal struct SystemOptionsC
    {
        public double FTol;
        public double XTol;
        public uint MaxEvals;
        public double* Scale;
        public double* Step;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct SystemResultC
    {
        public double Residual;
        public double Condition;
        public uint Iterations;
        public uint Evaluations;
        public uint JacobianEvaluations;
        public int Stop;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct SystemOptionsF32C
    {
        public float FTol;
        public float XTol;
        public uint MaxEvals;
        public float* Scale;
        public float* Step;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct SystemResultF32C
    {
        public float Residual;
        public float Condition;
        public uint Iterations;
        public uint Evaluations;
        public uint JacobianEvaluations;
        public int Stop;
    }

    [LibraryImport(Library, EntryPoint = "rm_roots_system_work_len")]
    internal static partial uint SystemWorkLen(uint n);

    [LibraryImport(Library, EntryPoint = "rm_roots_system_options_default")]
    internal static partial int SystemOptionsDefault(SystemOptionsC* output);

    [LibraryImport(Library, EntryPoint = "rm_roots_system_options_default_f32")]
    internal static partial int SystemOptionsDefaultF32(SystemOptionsF32C* output);

    [LibraryImport(Library, EntryPoint = "rm_roots_solve_system")]
    internal static partial int SolveSystem(delegate* unmanaged[Cdecl]<double*, double*, void*, int> f, void* ctx, uint n,
        double* x, double* fx, SystemOptionsC* options, double* work, uint workLen, SystemResultC* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_solve_system_with_jacobian")]
    internal static partial int SolveSystemWithJacobian(delegate* unmanaged[Cdecl]<double*, double*, void*, int> f,
        delegate* unmanaged[Cdecl]<double*, double*, void*, int> jac, void* ctx, uint n,
        double* x, double* fx, SystemOptionsC* options, double* work, uint workLen, SystemResultC* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_solve_system_f32")]
    internal static partial int SolveSystemF32(delegate* unmanaged[Cdecl]<float*, float*, void*, int> f, void* ctx, uint n,
        float* x, float* fx, SystemOptionsF32C* options, float* work, uint workLen, SystemResultF32C* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_solve_system_with_jacobian_f32")]
    internal static partial int SolveSystemWithJacobianF32(delegate* unmanaged[Cdecl]<float*, float*, void*, int> f,
        delegate* unmanaged[Cdecl]<float*, float*, void*, int> jac, void* ctx, uint n,
        float* x, float* fx, SystemOptionsF32C* options, float* work, uint workLen, SystemResultF32C* output, ErrorF32* detail);
}

// Systems of n nonlinear equations in n unknowns (n from 1 to 50), part of the Roots class.
public static unsafe partial class Roots
{
    /// <summary>The largest number of unknowns.</summary>
    public const int MaxUnknowns = 50;

    private sealed class SysContext<T>(int n, Delegate f, Delegate? jac)
    {
        public readonly int N = n;
        public readonly Delegate F = f;
        public readonly Delegate? Jac = jac;
        public Exception? Failure;
    }

    private static SysContext<T> SysTarget<T>(void* ctx) => (SysContext<T>)GCHandle.FromIntPtr((IntPtr)ctx).Target!;

    private static int Run<T>(void* ctx, T* x, T* output, bool jacobian, Func<SysContext<T>, int, int> call)
        where T : unmanaged
    {
        _ = x;
        _ = output;
        var c = SysTarget<T>(ctx);
        if (c.Failure is not null)
        {
            return 0;
        }

        try
        {
            return call(c, jacobian ? c.N * c.N : c.N);
        }
        catch (Exception ex)
        {
            c.Failure = ex;
            return 0;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static int CallF(double* x, double* output, void* ctx) => Run<double>(ctx, x, output, false, (c, rows) =>
        ((SystemFunction)c.F)(new ReadOnlySpan<double>(x, c.N), new Span<double>(output, rows)) ? 1 : 0);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static int CallJ(double* x, double* output, void* ctx) => Run<double>(ctx, x, output, true, (c, rows) =>
        ((SystemFunction)c.Jac!)(new ReadOnlySpan<double>(x, c.N), new Span<double>(output, rows)) ? 1 : 0);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static int CallFF32(float* x, float* output, void* ctx) => Run<float>(ctx, x, output, false, (c, rows) =>
        ((SystemFunctionF32)c.F)(new ReadOnlySpan<float>(x, c.N), new Span<float>(output, rows)) ? 1 : 0);

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static int CallJF32(float* x, float* output, void* ctx) => Run<float>(ctx, x, output, true, (c, rows) =>
        ((SystemFunctionF32)c.Jac!)(new ReadOnlySpan<float>(x, c.N), new Span<float>(output, rows)) ? 1 : 0);

    /// <summary>Returns the work length of the C library for n unknowns: 2 n^2 + 11 n, or 0 for n outside 1 to 50.</summary>
    public static uint SystemWorkLen(uint n) => Native.SystemWorkLen(n);

    /// <summary>Returns the default system options of the C library (double).</summary>
    public static SystemOptions SystemOptionsDefault()
    {
        LibraryLoader.Install();
        Native.SystemOptionsC o = default;
        _ = Native.SystemOptionsDefault(&o);
        return new SystemOptions(o.FTol, o.XTol, o.MaxEvals);
    }

    /// <summary>Returns the default system options of the C library (float).</summary>
    public static SystemOptionsF32 SystemOptionsDefaultF32()
    {
        LibraryLoader.Install();
        Native.SystemOptionsF32C o = default;
        _ = Native.SystemOptionsDefaultF32(&o);
        return new SystemOptionsF32(o.FTol, o.XTol, o.MaxEvals);
    }

    private static RootsException SysInvalid(string reason) =>
        new(ErrorKind.InvalidInput, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, reason);

    private static void SysFail(int status, int kind, double x, double value, string reason) =>
        throw new RootsException(RootsException.FromKind(kind), x, value, double.NaN, double.NaN, double.NaN, double.NaN, reason);

    private static string ReasonOf(byte* reason)
    {
        string text = Marshal.PtrToStringUTF8((IntPtr)reason, 64) ?? string.Empty;
        int end = text.IndexOf('\0');
        return end < 0 ? text : text[..end];
    }

    /// <summary>Solves F(x) = 0 with a difference Jacobian. The function writes n residuals; it returns false to refuse a point.</summary>
    public static SystemRoot SolveSystem(SystemFunction f, double[] x0, SystemOptions? options = null) =>
        Solve(f, null, x0, options);

    /// <summary>Solves F(x) = 0 with the Jacobian of the caller (row-major n*n, out[i*n+j] = dF_i/dx_j).</summary>
    public static SystemRoot SolveSystemWithJacobian(SystemFunction f, SystemFunction jac, double[] x0, SystemOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(jac);
        return Solve(f, jac, x0, options);
    }

    private static SystemRoot Solve(SystemFunction f, SystemFunction? jac, double[] x0, SystemOptions? options)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentNullException.ThrowIfNull(x0);
        LibraryLoader.Install();
        int n = x0.Length;
        if (n is < 1 or > MaxUnknowns)
        {
            throw SysInvalid("n outside 1 to 50");
        }

        var v = options ?? SystemOptionsDefault();
        if (v.Scale is { } sc && sc.Length != n || v.Step is { } st && st.Length != n)
        {
            throw SysInvalid("scale and step need n values");
        }

        var x = (double[])x0.Clone();
        var fx = new double[n];
        var work = new double[Native.SystemWorkLen((uint)n)];
        var ctx = new SysContext<double>(n, f, jac);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            Native.SystemResultC r = default;
            Native.Error e = default;
            int status;
            fixed (double* px = x, pfx = fx, pw = work, ps = v.Scale, pst = v.Step)
            {
                var o = new Native.SystemOptionsC { FTol = v.FTol, XTol = v.XTol, MaxEvals = v.MaxEvals, Scale = ps, Step = pst };
                void* h = (void*)GCHandle.ToIntPtr(handle);
                status = jac is null
                    ? Native.SolveSystem(&CallF, h, (uint)n, px, pfx, &o, pw, (uint)work.Length, &r, &e)
                    : Native.SolveSystemWithJacobian(&CallF, &CallJ, h, (uint)n, px, pfx, &o, pw, (uint)work.Length, &r, &e);
            }

            if (ctx.Failure is not null)
            {
                ExceptionDispatchInfo.Capture(ctx.Failure).Throw();
            }

            if (status != 0)
            {
                SysFail(status, status, e.X, e.Value, ReasonOf(e.Reason));
            }

            return new SystemRoot(x, fx, (SystemStop)r.Stop, r.Residual, r.Condition, r.Iterations, r.Evaluations, r.JacobianEvaluations);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Solves F(x) = 0 in float with a difference Jacobian.</summary>
    public static SystemRootF32 SolveSystem(SystemFunctionF32 f, float[] x0, SystemOptionsF32? options = null) =>
        SolveF32(f, null, x0, options);

    /// <summary>Solves F(x) = 0 in float with the Jacobian of the caller.</summary>
    public static SystemRootF32 SolveSystemWithJacobian(SystemFunctionF32 f, SystemFunctionF32 jac, float[] x0, SystemOptionsF32? options = null)
    {
        ArgumentNullException.ThrowIfNull(jac);
        return SolveF32(f, jac, x0, options);
    }

    private static SystemRootF32 SolveF32(SystemFunctionF32 f, SystemFunctionF32? jac, float[] x0, SystemOptionsF32? options)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentNullException.ThrowIfNull(x0);
        LibraryLoader.Install();
        int n = x0.Length;
        if (n is < 1 or > MaxUnknowns)
        {
            throw SysInvalid("n outside 1 to 50");
        }

        var v = options ?? SystemOptionsDefaultF32();
        if (v.Scale is { } sc && sc.Length != n || v.Step is { } st && st.Length != n)
        {
            throw SysInvalid("scale and step need n values");
        }

        var x = (float[])x0.Clone();
        var fx = new float[n];
        var work = new float[Native.SystemWorkLen((uint)n)];
        var ctx = new SysContext<float>(n, f, jac);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            Native.SystemResultF32C r = default;
            Native.ErrorF32 e = default;
            int status;
            fixed (float* px = x, pfx = fx, pw = work, ps = v.Scale, pst = v.Step)
            {
                var o = new Native.SystemOptionsF32C { FTol = v.FTol, XTol = v.XTol, MaxEvals = v.MaxEvals, Scale = ps, Step = pst };
                void* h = (void*)GCHandle.ToIntPtr(handle);
                status = jac is null
                    ? Native.SolveSystemF32(&CallFF32, h, (uint)n, px, pfx, &o, pw, (uint)work.Length, &r, &e)
                    : Native.SolveSystemWithJacobianF32(&CallFF32, &CallJF32, h, (uint)n, px, pfx, &o, pw, (uint)work.Length, &r, &e);
            }

            if (ctx.Failure is not null)
            {
                ExceptionDispatchInfo.Capture(ctx.Failure).Throw();
            }

            if (status != 0)
            {
                SysFail(status, status, e.X, e.Value, ReasonOf(e.Reason));
            }

            return new SystemRootF32(x, fx, (SystemStop)r.Stop, r.Residual, r.Condition, r.Iterations, r.Evaluations, r.JacobianEvaluations);
        }
        finally
        {
            handle.Free();
        }
    }
}
