// P/Invoke declarations for the real root count and isolation functions of the C library.
using System.Runtime.InteropServices;

namespace RiceMath.Roots;

internal static unsafe partial class Native
{
    [StructLayout(LayoutKind.Sequential)]
    internal struct Refined
    {
        public double Root;
        public double Width;
    }

    [LibraryImport(Library, EntryPoint = "rm_roots_count_real_roots")]
    internal static partial int CountRealRoots(long* c, nuint n, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_count_positive_roots")]
    internal static partial int CountPositiveRoots(long* c, nuint n, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_count_negative_roots")]
    internal static partial int CountNegativeRoots(long* c, nuint n, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_has_multiple_root")]
    internal static partial int HasMultipleRoot(long* c, nuint n, int* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_sign_changes")]
    internal static partial int SignChanges(long* c, nuint n, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_root_bound")]
    internal static partial int RootBound(long* c, nuint n, double* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_count_real_roots_rational")]
    internal static partial int CountRealRootsRational(long* num, nuint numN, long* den, nuint denN, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_count_real_roots_in")]
    internal static partial int CountRealRootsIn(long* c, nuint n, long aNum, long aDen, long bNum, long bDen, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_count_real_roots_in_rational")]
    internal static partial int CountRealRootsInRational(long* num, nuint numN, long* den, nuint denN,
        long aNum, long aDen, long bNum, long bDen, uint* output, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_isolate_real_roots")]
    internal static partial int IsolateRealRoots(long* c, nuint n, double* pairs, nuint cap, nuint* count, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_refine_real_roots")]
    internal static partial int RefineRealRoots(long* c, nuint n, double* pairs, nuint m, double tolerance,
        Refined* output, nuint cap, nuint* count, Error* detail);

    [LibraryImport(Library, EntryPoint = "rm_roots_real_roots")]
    internal static partial int RealRoots(long* c, nuint n, Refined* output, nuint cap, nuint* count, Error* detail);
}
