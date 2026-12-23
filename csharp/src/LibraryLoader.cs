// Finds the C library: RICEMATH_ROOTS_LIB, then the package, then the system search.
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Roots;

internal static class LibraryLoader
{
    internal const string Variable = "RICEMATH_ROOTS_LIB";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_roots_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_roots_capi.dylib"
        : "libricemath_roots_capi.so";

    private static string PortableRid
    {
        get
        {
            string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
            return os + "-" + RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        }
    }

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(LibraryLoader).Assembly, Resolve);
            installed = true;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out var handle))
            {
                return handle;
            }

            throw Missing($"{Variable} is set to \"{file}\", which cannot be loaded");
        }

        foreach (string rid in new[] { RuntimeInformation.RuntimeIdentifier, PortableRid })
        {
            string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out var packagedHandle))
            {
                return packagedHandle;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out var systemHandle))
        {
            return systemHandle;
        }

        throw Missing("no library was found in the package or on the system search path");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"Cannot load the RiceMath roots C library: {why}. Set the environment variable {Variable} to the full path of {FileName}.");
}
