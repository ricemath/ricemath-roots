// P/Invoke declarations for the C library ricemath_roots_capi.
using System.Runtime.InteropServices;

namespace RiceMath.Roots;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_roots_capi";

    [StructLayout(LayoutKind.Sequential)]
    internal struct Options
    {
        public double Xtol;
        public double Rtol;
        public uint MaxIter;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Result
    {
        public double Root;
        public double Value;
        public double Lo;
        public double Hi;
        public uint Iterations;
        public uint Evaluations;
        public int Stop;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Bracket
    {
        public double Lo;
        public double Hi;
        public double FLo;
        public double FHi;
        public uint Evaluations;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Error
    {
        public int Status;
        public double X;
        public double Value;
        public double Lo;
        public double Hi;
        public double FLo;
        public double FHi;
        public fixed byte Reason[64];
    }

    [LibraryImport(Library, EntryPoint = "rm_roots_options_default")]
    internal static partial int OptionsDefault(Options* output);

    [LibraryImport(Library, EntryPoint = "rm_roots_bisect_detail")]
    internal static partial int Bisect(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_brent_detail")]
    internal static partial int Brent(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_toms748_detail")]
    internal static partial int Toms748(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_chandrupatla_detail")]
    internal static partial int Chandrupatla(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_itp_detail")]
    internal static partial int Itp(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_ridders_detail")]
    internal static partial int Ridders(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_newton_detail")]
    internal static partial int Newton(delegate* unmanaged[Cdecl]<double, void*, double*, double*, void> f, void* ctx,
        double a, double b, double x0, Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_halley_detail")]
    internal static partial int Halley(delegate* unmanaged[Cdecl]<double, void*, double*, double*, double*, void> f, void* ctx,
        double a, double b, double x0, Options* options, Result* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_expand_bracket_detail")]
    internal static partial int ExpandBracket(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, double a, double b,
        double factor, uint maxSteps, Bracket* output, Error* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct OptionsF32
    {
        public float Xtol;
        public float Rtol;
        public uint MaxIter;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct ResultF32
    {
        public float Root;
        public float Value;
        public float Lo;
        public float Hi;
        public uint Iterations;
        public uint Evaluations;
        public int Stop;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct BracketF32
    {
        public float Lo;
        public float Hi;
        public float FLo;
        public float FHi;
        public uint Evaluations;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct ErrorF32
    {
        public int Status;
        public float X;
        public float Value;
        public float Lo;
        public float Hi;
        public float FLo;
        public float FHi;
        public fixed byte Reason[64];
    }

    [LibraryImport(Library, EntryPoint = "rm_roots_options_default_f32")]
    internal static partial int OptionsDefaultF32(OptionsF32* output);

    [LibraryImport(Library, EntryPoint = "rm_roots_bisect_detail_f32")]
    internal static partial int BisectF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_brent_detail_f32")]
    internal static partial int BrentF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_toms748_detail_f32")]
    internal static partial int Toms748F32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_chandrupatla_detail_f32")]
    internal static partial int ChandrupatlaF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_itp_detail_f32")]
    internal static partial int ItpF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_ridders_detail_f32")]
    internal static partial int RiddersF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_newton_detail_f32")]
    internal static partial int NewtonF32(delegate* unmanaged[Cdecl]<float, void*, float*, float*, void> f, void* ctx,
        float a, float b, float x0, OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_halley_detail_f32")]
    internal static partial int HalleyF32(delegate* unmanaged[Cdecl]<float, void*, float*, float*, float*, void> f, void* ctx,
        float a, float b, float x0, OptionsF32* options, ResultF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_expand_bracket_detail_f32")]
    internal static partial int ExpandBracketF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, float a, float b,
        float factor, uint maxSteps, BracketF32* output, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_quadratic")]
    internal static partial int Quadratic(double a, double b, double c, double* re, double* im, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_cubic")]
    internal static partial int Cubic(double a, double b, double c, double d, double* re, double* im, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_polynomial")]
    internal static partial int Polynomial(double* coefficients, nuint count, double* re, double* im, double* work, nuint workLen,
        uint maxIter, uint* sweeps, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_polynomial_errors")]
    internal static partial int PolynomialErrors(double* coefficients, nuint count, double* re, double* im, double* errors, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_quadratic_f32")]
    internal static partial int QuadraticF32(float a, float b, float c, float* re, float* im, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_cubic_f32")]
    internal static partial int CubicF32(float a, float b, float c, float d, float* re, float* im, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_polynomial_f32")]
    internal static partial int PolynomialF32(float* coefficients, nuint count, float* re, float* im, float* work, nuint workLen,
        uint maxIter, uint* sweeps, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_polynomial_errors_f32")]
    internal static partial int PolynomialErrorsF32(float* coefficients, nuint count, float* re, float* im, float* errors, ErrorF32* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_polynomial_work_len")]
    internal static partial nuint PolynomialWorkLen(nuint degree);

    [LibraryImport(Library, EntryPoint = "rm_roots_status_name")]
    internal static partial IntPtr StatusName(int status);

    [LibraryImport(Library, EntryPoint = "rm_roots_version")]
    internal static partial IntPtr Version();
}
