// Public API of RiceMath.Roots.
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.Roots;

/// <summary>Root finding over the C library ricemath_roots_capi.</summary>
public static unsafe partial class Roots
{
    private sealed class Context<TFunc>(TFunc function)
        where TFunc : Delegate
    {
        public readonly TFunc Function = function;
        public Exception? Failure;

        public void Rethrow()
        {
            if (Failure is not null)
            {
                ExceptionDispatchInfo.Capture(Failure).Throw();
            }
        }
    }

    private static Context<TFunc> Target<TFunc>(void* ctx)
        where TFunc : Delegate
        => (Context<TFunc>)GCHandle.FromIntPtr((IntPtr)ctx).Target!;

    /// <summary>Returns the version string of the C library.</summary>
    public static string Version()
    {
        LibraryLoader.Install();
        return Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
    }

    /// <summary>Returns the name that the C library gives to an error kind.</summary>
    public static string StatusName(ErrorKind kind)
    {
        LibraryLoader.Install();
        return Marshal.PtrToStringUTF8(Native.StatusName((int)kind)) ?? string.Empty;
    }

    /// <summary>Returns the default options of the C library.</summary>
    public static Options OptionsDefault()
    {
        LibraryLoader.Install();
        Native.Options o = default;
        if (Native.OptionsDefault(&o) != 0)
        {
            throw new RootsException(ErrorKind.NullPointer, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, "options");
        }

        return new Options(o.Xtol, o.Rtol, o.MaxIter);
    }

    private static Native.Options ToNative(Options? options)
    {
        var v = options ?? OptionsDefault();
        return new Native.Options { Xtol = v.Xtol, Rtol = v.Rtol, MaxIter = v.MaxIter };
    }

    private static void Check(int status, Native.Error* e)
    {
        if (status == 0)
        {
            return;
        }

        string reason = Marshal.PtrToStringUTF8((IntPtr)e->Reason, 64) ?? string.Empty;
        int end = reason.IndexOf('\0');
        throw new RootsException(
            RootsException.FromKind(status), e->X, e->Value, e->Lo, e->Hi, e->FLo, e->FHi, end < 0 ? reason : reason[..end]);
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static double Call(double x, void* ctx)
    {
        var c = Target<Func<double, double>>(ctx);
        if (c.Failure is not null)
        {
            return double.NaN;
        }

        try
        {
            return c.Function(x);
        }
        catch (Exception ex)
        {
            c.Failure = ex;
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static void Call1(double x, void* ctx, double* value, double* d1)
    {
        var c = Target<Func<double, (double Value, double D1)>>(ctx);
        try
        {
            if (c.Failure is not null)
            {
                throw c.Failure;
            }

            var r = c.Function(x);
            *value = r.Value;
            *d1 = r.D1;
        }
        catch (Exception ex)
        {
            c.Failure ??= ex;
            *value = double.NaN;
            *d1 = double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static void Call2(double x, void* ctx, double* value, double* d1, double* d2)
    {
        var c = Target<Func<double, (double Value, double D1, double D2)>>(ctx);
        try
        {
            if (c.Failure is not null)
            {
                throw c.Failure;
            }

            var r = c.Function(x);
            *value = r.Value;
            *d1 = r.D1;
            *d2 = r.D2;
        }
        catch (Exception ex)
        {
            c.Failure ??= ex;
            *value = double.NaN;
            *d1 = double.NaN;
            *d2 = double.NaN;
        }
    }

    private delegate int BracketedNative(
        delegate* unmanaged[Cdecl]<double, void*, double> f,
        void* ctx,
        double a,
        double b,
        Native.Options* options,
        Native.Result* output,
        Native.Error* detail);

    private static Result Finish(Native.Result r) =>
        new(r.Root, r.Value, r.Lo, r.Hi, r.Iterations, r.Evaluations, (StopReason)r.Stop);

    private static Result RunBracketed(BracketedNative native, Func<double, double> f, double a, double b, Options? options)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<double, double>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            var o = ToNative(options);
            Native.Result r = default;
            Native.Error e = default;
            int status = native(&Call, (void*)GCHandle.ToIntPtr(handle), a, b, &o, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return Finish(r);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Finds a root of f in [a, b] by bisect. The interval needs a sign change.</summary>
    public static Result Bisect(Func<double, double> f, double a, double b, Options? options = null) =>
        RunBracketed(Native.Bisect, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by brent. The interval needs a sign change.</summary>
    public static Result Brent(Func<double, double> f, double a, double b, Options? options = null) =>
        RunBracketed(Native.Brent, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by toms748. The interval needs a sign change.</summary>
    public static Result Toms748(Func<double, double> f, double a, double b, Options? options = null) =>
        RunBracketed(Native.Toms748, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by chandrupatla. The interval needs a sign change.</summary>
    public static Result Chandrupatla(Func<double, double> f, double a, double b, Options? options = null) =>
        RunBracketed(Native.Chandrupatla, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by itp. The interval needs a sign change.</summary>
    public static Result Itp(Func<double, double> f, double a, double b, Options? options = null) =>
        RunBracketed(Native.Itp, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by ridders. The interval needs a sign change.</summary>
    public static Result Ridders(Func<double, double> f, double a, double b, Options? options = null) =>
        RunBracketed(Native.Ridders, f, a, b, options);

    /// <summary>Finds a root by safeguarded Newton steps. f returns the value and the first derivative.</summary>
    public static Result Newton(Func<double, (double Value, double D1)> f, double a, double b, double x0, Options? options = null)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<double, (double Value, double D1)>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            var o = ToNative(options);
            Native.Result r = default;
            Native.Error e = default;
            int status = Native.Newton(&Call1, (void*)GCHandle.ToIntPtr(handle), a, b, x0, &o, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return Finish(r);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Finds a root by safeguarded Halley steps. f returns the value and two derivatives.</summary>
    public static Result Halley(Func<double, (double Value, double D1, double D2)> f, double a, double b, double x0, Options? options = null)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<double, (double Value, double D1, double D2)>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            var o = ToNative(options);
            Native.Result r = default;
            Native.Error e = default;
            int status = Native.Halley(&Call2, (void*)GCHandle.ToIntPtr(handle), a, b, x0, &o, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return Finish(r);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Widens [a, b] by factor around its centre, up to maxSteps times, until it holds a sign change.</summary>
    public static Bracket ExpandBracket(Func<double, double> f, double a, double b, double factor, uint maxSteps)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<double, double>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            Native.Bracket r = default;
            Native.Error e = default;
            int status = Native.ExpandBracket(&Call, (void*)GCHandle.ToIntPtr(handle), a, b, factor, maxSteps, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return new Bracket(r.Lo, r.Hi, r.FLo, r.FHi, r.Evaluations);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Returns the default options of the C library.</summary>
    public static OptionsF32 OptionsDefaultF32()
    {
        LibraryLoader.Install();
        Native.OptionsF32 o = default;
        if (Native.OptionsDefaultF32(&o) != 0)
        {
            throw new RootsException(ErrorKind.NullPointer, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, double.NaN, "options");
        }

        return new OptionsF32(o.Xtol, o.Rtol, o.MaxIter);
    }

    private static Native.OptionsF32 ToNative(OptionsF32? options)
    {
        var v = options ?? OptionsDefaultF32();
        return new Native.OptionsF32 { Xtol = v.Xtol, Rtol = v.Rtol, MaxIter = v.MaxIter };
    }

    private static void Check(int status, Native.ErrorF32* e)
    {
        if (status == 0)
        {
            return;
        }

        string reason = Marshal.PtrToStringUTF8((IntPtr)e->Reason, 64) ?? string.Empty;
        int end = reason.IndexOf('\0');
        throw new RootsException(
            RootsException.FromKind(status), e->X, e->Value, e->Lo, e->Hi, e->FLo, e->FHi, end < 0 ? reason : reason[..end]);
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static float CallF32(float x, void* ctx)
    {
        var c = Target<Func<float, float>>(ctx);
        if (c.Failure is not null)
        {
            return float.NaN;
        }

        try
        {
            return c.Function(x);
        }
        catch (Exception ex)
        {
            c.Failure = ex;
            return float.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static void Call1F32(float x, void* ctx, float* value, float* d1)
    {
        var c = Target<Func<float, (float Value, float D1)>>(ctx);
        try
        {
            if (c.Failure is not null)
            {
                throw c.Failure;
            }

            var r = c.Function(x);
            *value = r.Value;
            *d1 = r.D1;
        }
        catch (Exception ex)
        {
            c.Failure ??= ex;
            *value = float.NaN;
            *d1 = float.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static void Call2F32(float x, void* ctx, float* value, float* d1, float* d2)
    {
        var c = Target<Func<float, (float Value, float D1, float D2)>>(ctx);
        try
        {
            if (c.Failure is not null)
            {
                throw c.Failure;
            }

            var r = c.Function(x);
            *value = r.Value;
            *d1 = r.D1;
            *d2 = r.D2;
        }
        catch (Exception ex)
        {
            c.Failure ??= ex;
            *value = float.NaN;
            *d1 = float.NaN;
            *d2 = float.NaN;
        }
    }

    private delegate int BracketedF32Native(
        delegate* unmanaged[Cdecl]<float, void*, float> f,
        void* ctx,
        float a,
        float b,
        Native.OptionsF32* options,
        Native.ResultF32* output,
        Native.ErrorF32* detail);

    private static ResultF32 Finish(Native.ResultF32 r) =>
        new(r.Root, r.Value, r.Lo, r.Hi, r.Iterations, r.Evaluations, (StopReason)r.Stop);

    private static ResultF32 RunBracketedF32(BracketedF32Native native, Func<float, float> f, float a, float b, OptionsF32? options)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<float, float>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            var o = ToNative(options);
            Native.ResultF32 r = default;
            Native.ErrorF32 e = default;
            int status = native(&CallF32, (void*)GCHandle.ToIntPtr(handle), a, b, &o, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return Finish(r);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Finds a root of f in [a, b] by bisect. The interval needs a sign change.</summary>
    public static ResultF32 Bisect(Func<float, float> f, float a, float b, OptionsF32? options = null) =>
        RunBracketedF32(Native.BisectF32, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by brent. The interval needs a sign change.</summary>
    public static ResultF32 Brent(Func<float, float> f, float a, float b, OptionsF32? options = null) =>
        RunBracketedF32(Native.BrentF32, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by toms748. The interval needs a sign change.</summary>
    public static ResultF32 Toms748(Func<float, float> f, float a, float b, OptionsF32? options = null) =>
        RunBracketedF32(Native.Toms748F32, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by chandrupatla. The interval needs a sign change.</summary>
    public static ResultF32 Chandrupatla(Func<float, float> f, float a, float b, OptionsF32? options = null) =>
        RunBracketedF32(Native.ChandrupatlaF32, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by itp. The interval needs a sign change.</summary>
    public static ResultF32 Itp(Func<float, float> f, float a, float b, OptionsF32? options = null) =>
        RunBracketedF32(Native.ItpF32, f, a, b, options);

    /// <summary>Finds a root of f in [a, b] by ridders. The interval needs a sign change.</summary>
    public static ResultF32 Ridders(Func<float, float> f, float a, float b, OptionsF32? options = null) =>
        RunBracketedF32(Native.RiddersF32, f, a, b, options);

    /// <summary>Finds a root by safeguarded Newton steps. f returns the value and the first derivative.</summary>
    public static ResultF32 Newton(Func<float, (float Value, float D1)> f, float a, float b, float x0, OptionsF32? options = null)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<float, (float Value, float D1)>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            var o = ToNative(options);
            Native.ResultF32 r = default;
            Native.ErrorF32 e = default;
            int status = Native.NewtonF32(&Call1F32, (void*)GCHandle.ToIntPtr(handle), a, b, x0, &o, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return Finish(r);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Finds a root by safeguarded Halley steps. f returns the value and two derivatives.</summary>
    public static ResultF32 Halley(Func<float, (float Value, float D1, float D2)> f, float a, float b, float x0, OptionsF32? options = null)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<float, (float Value, float D1, float D2)>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            var o = ToNative(options);
            Native.ResultF32 r = default;
            Native.ErrorF32 e = default;
            int status = Native.HalleyF32(&Call2F32, (void*)GCHandle.ToIntPtr(handle), a, b, x0, &o, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return Finish(r);
        }
        finally
        {
            handle.Free();
        }
    }

    /// <summary>Widens [a, b] by factor around its centre, up to maxSteps times, until it holds a sign change.</summary>
    public static BracketF32 ExpandBracket(Func<float, float> f, float a, float b, float factor, uint maxSteps)
    {
        ArgumentNullException.ThrowIfNull(f);
        LibraryLoader.Install();
        var ctx = new Context<Func<float, float>>(f);
        var handle = GCHandle.Alloc(ctx);
        try
        {
            Native.BracketF32 r = default;
            Native.ErrorF32 e = default;
            int status = Native.ExpandBracketF32(&CallF32, (void*)GCHandle.ToIntPtr(handle), a, b, factor, maxSteps, &r, &e);
            ctx.Rethrow();
            Check(status, &e);
            return new BracketF32(r.Lo, r.Hi, r.FLo, r.FHi, r.Evaluations);
        }
        finally
        {
            handle.Free();
        }
    }
}
