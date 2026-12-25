// Result types, options and the exception of RiceMath.Roots.
namespace RiceMath.Roots;

/// <summary>Why the C library reported a failure.</summary>
public enum ErrorKind
{
    /// <summary>The interval has no sign change.</summary>
    NoSignChange = 1,

    /// <summary>The function returned NaN or infinity.</summary>
    NonFiniteValue = 2,

    /// <summary>An input or an option is not valid.</summary>
    InvalidInput = 3,

    /// <summary>The iteration limit was reached. X holds the best estimate.</summary>
    IterationLimit = 4,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 5,

    /// <summary>The C library caught a panic.</summary>
    Panic = 6,

    /// <summary>The C library reported an unknown error.</summary>
    UnknownError = 7,

    /// <summary>The exact integer arithmetic of the root count overflowed.</summary>
    Overflow = 8,
}

/// <summary>The reason a solver stopped.</summary>
public enum StopReason
{
    /// <summary>No stop reason.</summary>
    None = 0,

    /// <summary>The function value was exactly zero.</summary>
    ExactZero = 1,

    /// <summary>The interval is within the tolerance.</summary>
    Tolerance = 2,

    /// <summary>The interval cannot shrink further.</summary>
    NoProgress = 3,
}

/// <summary>Options of a double solver.</summary>
public readonly record struct Options(double Xtol, double Rtol, uint MaxIter);

/// <summary>Options of a float solver.</summary>
public readonly record struct OptionsF32(float Xtol, float Rtol, uint MaxIter);

/// <summary>Result of a double solver.</summary>
public readonly record struct Result(
    double Root, double Value, double Lo, double Hi, uint Iterations, uint Evaluations, StopReason Stop);

/// <summary>Result of a float solver.</summary>
public readonly record struct ResultF32(
    float Root, float Value, float Lo, float Hi, uint Iterations, uint Evaluations, StopReason Stop);

/// <summary>A refined real root and the width of the bracket that holds it.</summary>
public readonly record struct RefinedRoot(double Root, double Width);

/// <summary>A bracket with a sign change, in double.</summary>
public readonly record struct Bracket(double Lo, double Hi, double FLo, double FHi, uint Evaluations);

/// <summary>A bracket with a sign change, in float.</summary>
public readonly record struct BracketF32(float Lo, float Hi, float FLo, float FHi, uint Evaluations);

/// <summary>Raised when the C library reports an error. The fields are the C error detail.</summary>
public sealed class RootsException : Exception
{
    /// <summary>Creates the exception from the fields of the C error detail.</summary>
    public RootsException(ErrorKind kind, double x, double value, double lo, double hi, double fLo, double fHi, string reason)
        : base(Describe(kind, x, value, lo, hi, fLo, fHi, reason))
    {
        Kind = kind;
        X = x;
        Value = value;
        Lo = lo;
        Hi = hi;
        FLo = fLo;
        FHi = fHi;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The point of the error, or the best estimate for an iteration limit. NaN when unused.</summary>
    public double X { get; }

    /// <summary>The function value at X. NaN when unused.</summary>
    public double Value { get; }

    /// <summary>Lower end of the interval. NaN when unused.</summary>
    public double Lo { get; }

    /// <summary>Upper end of the interval. NaN when unused.</summary>
    public double Hi { get; }

    /// <summary>The function value at Lo. NaN when unused.</summary>
    public double FLo { get; }

    /// <summary>The function value at Hi. NaN when unused.</summary>
    public double FHi { get; }

    /// <summary>Text of the reason for invalid input, else empty.</summary>
    public string Reason { get; }

    internal static ErrorKind FromKind(int status) =>
        status is >= 1 and <= 8 ? (ErrorKind)status : ErrorKind.UnknownError;

    private static string Describe(ErrorKind kind, double x, double value, double lo, double hi, double fLo, double fHi, string reason)
    {
        var c = System.Globalization.CultureInfo.InvariantCulture;
        return string.Create(c, $"{kind}: x={x}, value={value}, lo={lo}, hi={hi}, fLo={fLo}, fHi={fHi}, reason=\"{reason}\"");
    }
}

/// <summary>A complex number with single precision parts (a root from the f32 functions).</summary>
public readonly record struct ComplexF32(float Re, float Im);
