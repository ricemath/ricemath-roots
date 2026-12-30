// Real root count and isolation (Sturm sequences) over the C library.
namespace RiceMath.Roots;

/// <summary>Real root count and isolation. Coefficients are long values, constant term first, degree 30 at most.</summary>
public static unsafe partial class Roots
{
    private const int MaxRoots = 31;

    private static uint CountCall(long[] c, delegate*<long*, nuint, uint*, Native.Error*, int> fn)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        uint v = 0;
        fixed (long* p = c)
        {
            Check(fn(p, (nuint)c.Length, &v, &e), &e);
        }

        return v;
    }

    /// <summary>Counts the distinct real roots of the polynomial. Throws RootsException (Overflow) when the exact arithmetic overflows.</summary>
    public static int CountRealRoots(long[] c) => (int)CountCall(c, &Native.CountRealRoots);

    /// <summary>Counts the distinct positive real roots.</summary>
    public static int CountPositiveRoots(long[] c) => (int)CountCall(c, &Native.CountPositiveRoots);

    /// <summary>Counts the distinct negative real roots.</summary>
    public static int CountNegativeRoots(long[] c) => (int)CountCall(c, &Native.CountNegativeRoots);

    /// <summary>Counts the sign changes of the coefficient sequence.</summary>
    public static int SignChanges(long[] c) => (int)CountCall(c, &Native.SignChanges);

    /// <summary>Returns true when the polynomial has a multiple root.</summary>
    public static bool HasMultipleRoot(long[] c)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        int v = 0;
        fixed (long* p = c)
        {
            Check(Native.HasMultipleRoot(p, (nuint)c.Length, &v, &e), &e);
        }

        return v != 0;
    }

    /// <summary>Returns a bound B so that every real root lies in [-B, B].</summary>
    public static double RootBound(long[] c)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        double v = 0;
        fixed (long* p = c)
        {
            Check(Native.RootBound(p, (nuint)c.Length, &v, &e), &e);
        }

        return v;
    }

    /// <summary>Counts the distinct real roots of num/den.</summary>
    public static int CountRealRootsRational(long[] num, long[] den)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        uint v = 0;
        fixed (long* pn = num)
        fixed (long* pd = den)
        {
            Check(Native.CountRealRootsRational(pn, (nuint)num.Length, pd, (nuint)den.Length, &v, &e), &e);
        }

        return (int)v;
    }

    /// <summary>Counts the distinct real roots in (a, b], with a = aNum/aDen and b = bNum/bDen.</summary>
    public static int CountRealRootsIn(long[] c, long aNum, long aDen, long bNum, long bDen)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        uint v = 0;
        fixed (long* p = c)
        {
            Check(Native.CountRealRootsIn(p, (nuint)c.Length, aNum, aDen, bNum, bDen, &v, &e), &e);
        }

        return (int)v;
    }

    /// <summary>Counts the distinct real roots of num/den in (a, b].</summary>
    public static int CountRealRootsInRational(long[] num, long[] den, long aNum, long aDen, long bNum, long bDen)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        uint v = 0;
        fixed (long* pn = num)
        fixed (long* pd = den)
        {
            Check(Native.CountRealRootsInRational(pn, (nuint)num.Length, pd, (nuint)den.Length, aNum, aDen, bNum, bDen, &v, &e), &e);
        }

        return (int)v;
    }

    /// <summary>Returns one interval (lo, hi] for each distinct real root, in increasing order.</summary>
    public static (double Lo, double Hi)[] IsolateRealRoots(long[] c)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        var pairs = new double[2 * MaxRoots];
        nuint count = 0;
        fixed (long* p = c)
        fixed (double* q = pairs)
        {
            Check(Native.IsolateRealRoots(p, (nuint)c.Length, q, MaxRoots, &count, &e), &e);
        }

        var result = new (double, double)[(int)count];
        for (int i = 0; i < result.Length; i++)
        {
            result[i] = (pairs[2 * i], pairs[(2 * i) + 1]);
        }

        return result;
    }

    /// <summary>Refines isolating intervals to the relative tolerance.</summary>
    public static RefinedRoot[] RefineRealRoots(long[] c, (double Lo, double Hi)[] intervals, double tolerance)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        var pairs = new double[Math.Max(2 * intervals.Length, 1)];
        for (int i = 0; i < intervals.Length; i++)
        {
            pairs[2 * i] = intervals[i].Lo;
            pairs[(2 * i) + 1] = intervals[i].Hi;
        }

        int cap = Math.Max(intervals.Length, 1);
        var output = new Native.Refined[cap];
        nuint count = 0;
        fixed (long* p = c)
        fixed (double* q = pairs)
        fixed (Native.Refined* o = output)
        {
            Check(Native.RefineRealRoots(p, (nuint)c.Length, q, (nuint)intervals.Length, tolerance, o, (nuint)cap, &count, &e), &e);
        }

        return ToRoots(output, (int)count);
    }

    /// <summary>Returns the distinct real roots in increasing order, each with the width of its bracket.</summary>
    public static RefinedRoot[] RealRoots(long[] c)
    {
        LibraryLoader.Install();
        Native.Error e = default;
        var output = new Native.Refined[MaxRoots];
        nuint count = 0;
        fixed (long* p = c)
        fixed (Native.Refined* o = output)
        {
            Check(Native.RealRoots(p, (nuint)c.Length, o, MaxRoots, &count, &e), &e);
        }

        return ToRoots(output, (int)count);
    }

    private static RefinedRoot[] ToRoots(Native.Refined[] output, int count)
    {
        var result = new RefinedRoot[count];
        for (int i = 0; i < count; i++)
        {
            result[i] = new RefinedRoot(output[i].Root, output[i].Width);
        }

        return result;
    }
}
