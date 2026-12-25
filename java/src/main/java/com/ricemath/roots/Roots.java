package com.ricemath.roots;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.io.IOException;
import java.nio.file.*;
import java.util.*;

/** Root finding through the C library. Each operation owns a confined arena.
 * Callbacks run synchronously on the calling thread. All numbers use the caller's units.
 */
// FFM is the explicit native boundary; arenas bound all argument and callback memory.
@SuppressWarnings("restricted")
public final class Roots {
    private Roots() {}
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    private static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    private static final AddressLayout P = ValueLayout.ADDRESS;
    private static final SymbolLookup LIB = load();

    /** Name the platform as {@code <os>-<arch>}, for example {@code linux-x86_64}. */
    private static String platformName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.contains("linux") ? "linux" : os.replaceAll("[^a-z0-9]+", "");
        String archName = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.replaceAll("[^a-z0-9_]+", "");
        return osName + "-" + archName;
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_roots_capi");
        String property = System.getProperty("ricemath.roots.lib");
        String environment = System.getenv("RICEMATH_ROOTS_LIB");
        List<Throwable> failures = new ArrayList<>();
        for (String path : new String[] {property, environment}) {
            if (path == null || path.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(path), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        String platform = System.getProperty("ricemath.roots.platform", platformName());
        try (var input = Roots.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (input != null) {
                // The temporary folder is private to this process and removed at exit.
                Path temp = Files.createTempDirectory("ricemath-roots-");
                Path library = temp.resolve(file);
                temp.toFile().deleteOnExit();
                library.toFile().deleteOnExit();
                Files.copy(input, library);
                return SymbolLookup.libraryLookup(library, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
            failures.add(e);
        }
        try {
            System.loadLibrary("ricemath_roots_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) { failures.add(e); }
        var error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
                + " (the jar holds no native/" + platform + "/" + file + ")"
                + "; set -Dricemath.roots.lib=/path/" + file
                + " or RICEMATH_ROOTS_LIB, or set java.library.path");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    static MethodHandle nativeFunction(String name, FunctionDescriptor descriptor) {
        return LINKER.downcallHandle(LIB.find("rm_roots_" + name).orElseThrow(
                () -> new UnsatisfiedLinkError("Missing rm_roots_" + name)), descriptor);
    }

    private static Object invoke(String name, FunctionDescriptor descriptor, Object... args) {
        try { return nativeFunction(name, descriptor).invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new AssertionError("Native invocation failed", e); }
    }

    /** Tolerances: xtol in input units, rtol dimensionless, maxIter a count.
     *
     * @param xtol xtol value
     *
     * @param rtol rtol value
     *
     * @param maxIter maxIter value
     */
    public record Options(double xtol, double rtol, long maxIter) {}

    /** Root, function value, final interval, counts and stop reason.
     *
     * @param root root value
     *
     * @param value value value
     *
     * @param lo lo value
     *
     * @param hi hi value
     *
     * @param iterations iterations value
     *
     * @param evaluations evaluations value
     *
     * @param stop stop value
     */
    public record Result(double root, double value, double lo, double hi, long iterations, long evaluations, Stop stop) {}

    /** Expanded interval, endpoint values and evaluation count.
     *
     * @param lo lo value
     *
     * @param hi hi value
     *
     * @param fLo fLo value
     *
     * @param fHi fHi value
     *
     * @param evaluations evaluations value
     */
    public record Bracket(double lo, double hi, double fLo, double fHi, long evaluations) {}

    /** Function value and derivatives in output units, output/input and output/input squared.
     *
     * @param value value value
     *
     * @param d1 d1 value
     *
     * @param d2 d2 value
     */
    public record Derivatives(double value, double d1, double d2) {}

    /** Tolerances: xtol in input units, rtol dimensionless, maxIter a count.
     *
     * @param xtol xtol value
     *
     * @param rtol rtol value
     *
     * @param maxIter maxIter value
     */
    public record OptionsF32(float xtol, float rtol, long maxIter) {}

    /** Root, function value, final interval, counts and stop reason.
     *
     * @param root root value
     *
     * @param value value value
     *
     * @param lo lo value
     *
     * @param hi hi value
     *
     * @param iterations iterations value
     *
     * @param evaluations evaluations value
     *
     * @param stop stop value
     */
    public record ResultF32(float root, float value, float lo, float hi, long iterations, long evaluations, Stop stop) {}

    /** Expanded interval, endpoint values and evaluation count.
     *
     * @param lo lo value
     *
     * @param hi hi value
     *
     * @param fLo fLo value
     *
     * @param fHi fHi value
     *
     * @param evaluations evaluations value
     */
    public record BracketF32(float lo, float hi, float fLo, float fHi, long evaluations) {}

    /** Function value and derivatives in output units, output/input and output/input squared.
     *
     * @param value value value
     *
     * @param d1 d1 value
     *
     * @param d2 d2 value
     */
    public record DerivativesF32(float value, float d1, float d2) {}

    /** Successful termination reason. */
    public enum Stop {
        /** An exact zero was found. */ EXACT_ZERO,
        /** The interval meets the tolerance. */ TOLERANCE,
        /** The interval endpoints are adjacent numbers. */ NO_PROGRESS
    }
    /** C error kinds in the order of the C status table. */
    public enum ErrorKind {
        /** Success, used only for statusName. */ OK,
        /** No sign change. */ NO_SIGN_CHANGE,
        /** Nonfinite callback value. */ NON_FINITE_VALUE,
        /** Invalid argument. */ INVALID_INPUT,
        /** Iteration budget exhausted. */ ITERATION_LIMIT,
        /** Missing pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unknown native error. */ UNKNOWN_ERROR,
        /** Overflow of the exact integer arithmetic of the root count. */ OVERFLOW
    }
    /** Unchecked C error, including all fields of its detail structure.
     * Unused numeric fields are NaN. No native status number escapes the binding.
     */
    public static final class RootsException extends RuntimeException {
        private static final long serialVersionUID = 1L;
        /** Error kind. */ public final ErrorKind kind;
        /** Evaluation point or best estimate. */ public final double x;
        /** Function value. */ public final double value;
        /** Lower interval end. */ public final double lo;
        /** Upper interval end. */ public final double hi;
        /** Function at lower end. */ public final double fLo;
        /** Function at upper end. */ public final double fHi;
        /** Native reason text. */ public final String reason;
        private RootsException(ErrorKind kind, double[] v, String reason) {
            super(kind + " x=" + v[0] + " value=" + v[1] + " lo=" + v[2]
                    + " hi=" + v[3] + " fLo=" + v[4] + " fHi=" + v[5] + " reason=" + reason);
            this.kind = kind; x = v[0]; value = v[1]; lo = v[2]; hi = v[3];
            fLo = v[4]; fHi = v[5]; this.reason = reason;
        }
    }

    /** Synchronous callback; runtime exceptions and errors are rethrown after C returns. */
    @FunctionalInterface
    public interface Function {
        /** Evaluate at x.
     * @param x input in caller units
     * @return function data */
        double apply(double x);
    }

    /** Synchronous callback; runtime exceptions and errors are rethrown after C returns. */
    @FunctionalInterface
    public interface FloatFunction extends Function {
        /** Evaluate after rounding to float.
         *
     * @param x input
         *
     * @return rounded function value
         */
        @Override
        default double apply(double x) { return apply((float) x); }
        /** Evaluate at x.
     * @param x input in caller units
     * @return function data */
        float apply(float x);
    }

    /** Synchronous callback; runtime exceptions and errors are rethrown after C returns. */
    @FunctionalInterface
    public interface DerivativeFunction {
        /** Evaluate at x.
     * @param x input in caller units
     * @return function data */
        Derivatives apply(double x);
    }

    /** Synchronous callback; runtime exceptions and errors are rethrown after C returns. */
    @FunctionalInterface
    public interface FloatDerivativeFunction {
        /** Evaluate at x.
     * @param x input in caller units
     * @return function data */
        DerivativesF32 apply(float x);
    }

    private static int count(long n) {
        if (n < 0 || n > 0xffff_ffffL) throw new IllegalArgumentException("count outside uint32 range");
        return (int) n;
    }
    private static double number(MemorySegment s, long offset, boolean single) {
        return single ? s.get(F, offset) : s.get(D, offset);
    }
    private static void put(MemorySegment s, long offset, double value, boolean single) {
        if (single) s.set(F, offset, (float) value); else s.set(D, offset, value);
    }
    private static void check(int status, MemorySegment detail, boolean single) {
        if (status == 0) return;
        int width = single ? 4 : 8;
        double[] values = new double[6];
        for (int j = 0; j < values.length; j++) values[j] = number(detail, (long) width * (j + 1), single);
        String reason = detail.getString((long) width * 7);
        ErrorKind kind = status > 0 && status < ErrorKind.values().length
                ? ErrorKind.values()[status] : ErrorKind.UNKNOWN_ERROR;
        throw new RootsException(kind, values, reason);
    }
    private static final class Callback {
        final Object function;
        Throwable failure;
        Callback(Object function) { this.function = Objects.requireNonNull(function); }
        void rethrow() {
            if (failure instanceof RuntimeException e) throw e;
            if (failure instanceof Error e) throw e;
            if (failure != null) throw new AssertionError(failure);
        }
        double value(double x, MemorySegment context) {
            if (failure != null) return Double.NaN;
            try { return ((Function) function).apply(x); }
            catch (Throwable e) { failure = e; return Double.NaN; }
        }
        float value32(float x, MemorySegment context) {
            if (failure != null) return Float.NaN;
            try { return ((FloatFunction) function).apply(x); }
            catch (Throwable e) { failure = e; return Float.NaN; }
        }
        void derivative(double x, MemorySegment context, MemorySegment v, MemorySegment d) {
            derivatives(x, v, d, MemorySegment.NULL, false);
        }
        void derivative32(float x, MemorySegment context, MemorySegment v, MemorySegment d) {
            derivatives(x, v, d, MemorySegment.NULL, true);
        }
        void second(double x, MemorySegment context, MemorySegment v, MemorySegment d, MemorySegment dd) {
            derivatives(x, v, d, dd, false);
        }
        void second32(float x, MemorySegment context, MemorySegment v, MemorySegment d, MemorySegment dd) {
            derivatives(x, v, d, dd, true);
        }
        void derivatives(double x, MemorySegment v, MemorySegment d, MemorySegment dd, boolean single) {
            double y = Double.NaN, dy = Double.NaN, ddy = Double.NaN;
            try {
                if (failure == null) {
                    if (single) {
                        var r = ((FloatDerivativeFunction) function).apply((float) x);
                        y = r.value(); dy = r.d1(); ddy = r.d2();
                    } else {
                        var r = ((DerivativeFunction) function).apply(x);
                        y = r.value(); dy = r.d1(); ddy = r.d2();
                    }
                }
            } catch (Throwable e) { failure = e; }
            int width = single ? 4 : 8;
            put(v.reinterpret(width), 0, y, single);
            put(d.reinterpret(width), 0, dy, single);
            if (!dd.equals(MemorySegment.NULL)) put(dd.reinterpret(width), 0, ddy, single);
        }
        MemorySegment stub(Arena arena, boolean single, int order) {
            ValueLayout scalar = single ? F : D;
            String name = new String[] {"value", "derivative", "second"}[order] + (single ? "32" : "");
            List<MemoryLayout> layouts = new ArrayList<>(List.of(scalar, P));
            for (int j = 0; j < order + (order > 0 ? 1 : 0); j++) layouts.add(P);
            FunctionDescriptor descriptor = order == 0
                    ? FunctionDescriptor.of(scalar, layouts.toArray(MemoryLayout[]::new))
                    : FunctionDescriptor.ofVoid(layouts.toArray(MemoryLayout[]::new));
            try {
                MethodHandle handle = MethodHandles.lookup().findVirtual(Callback.class, name,
                        descriptor.toMethodType()).bindTo(this);
                return LINKER.upcallStub(handle, descriptor, arena);
            } catch (NoSuchMethodException | IllegalAccessException e) { throw new AssertionError(e); }
        }
    }

    private static Object solve(String method, Object function, double a, double b, double extra,
            Object options, long steps, boolean single, int order, boolean expansion) {
        try (Arena arena = Arena.ofConfined()) {
            int width = single ? 4 : 8;
            MemorySegment out = arena.allocate(48, 8);
            MemorySegment detail = arena.allocate(120, 8);
            var callback = new Callback(function);
            List<MemoryLayout> types = new ArrayList<>(List.of(P, P, single ? F : D, single ? F : D));
            List<Object> args = new ArrayList<>(List.of(callback.stub(arena, single, order), MemorySegment.NULL));
            args.add(scalar(a, single)); args.add(scalar(b, single));
            if (expansion || order > 0) { types.add(single ? F : D); args.add(scalar(extra, single)); }
            if (expansion) { types.add(I); args.add(count(steps)); }
            else {
                MemorySegment opts = arena.allocate(24, 8);
                double xtol, rtol; long max;
                if (single) { var o = (OptionsF32) Objects.requireNonNull(options); xtol = o.xtol(); rtol = o.rtol(); max = o.maxIter(); }
                else { var o = (Options) Objects.requireNonNull(options); xtol = o.xtol(); rtol = o.rtol(); max = o.maxIter(); }
                put(opts, 0, xtol, single); put(opts, width, rtol, single); opts.set(I, 2L * width, count(max));
                types.add(P); args.add(opts);
            }
            types.add(P); types.add(P); args.add(out); args.add(detail);
            int status = (int) invoke(method + "_detail" + (single ? "_f32" : ""),
                    FunctionDescriptor.of(I, types.toArray(MemoryLayout[]::new)), args.toArray());
            callback.rethrow();
            check(status, detail, single);
            double x = number(out, 0, single), y = number(out, width, single);
            double lo = number(out, 2L * width, single), hi = number(out, 3L * width, single);
            long n = Integer.toUnsignedLong(out.get(I, 4L * width));
            if (expansion) return single ? new BracketF32((float) x, (float) y, (float) lo, (float) hi, n)
                    : new Bracket(x, y, lo, hi, n);
            long evaluations = Integer.toUnsignedLong(out.get(I, 4L * width + 4));
            Stop stop = Stop.values()[out.get(I, 4L * width + 8) - 1];
            return single ? new ResultF32((float) x, (float) y, (float) lo, (float) hi, n, evaluations, stop)
                    : new Result(x, y, lo, hi, n, evaluations, stop);
        }
    }
    private static Object scalar(double value, boolean single) {
        if (single) return Float.valueOf((float) value);
        return Double.valueOf(value);
    }

    /** Read the C default tolerances.
     * @return default options */
    public static Options optionsDefault() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            int status = (int) invoke("options_default", FunctionDescriptor.of(I, P), out);
            if (status != 0) throw new AssertionError("C default options failed");
            return new Options(number(out, 0, false), number(out, 8, false),
                    Integer.toUnsignedLong(out.get(I, 16)));
        }
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result bisect(Function f, double a, double b, Options options) {
        return (Result) solve("bisect", f, a, b, 0, options, 0, false, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result bisectDetail(Function f, double a, double b, Options options) {
        return bisect(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result brent(Function f, double a, double b, Options options) {
        return (Result) solve("brent", f, a, b, 0, options, 0, false, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result brentDetail(Function f, double a, double b, Options options) {
        return brent(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result toms748(Function f, double a, double b, Options options) {
        return (Result) solve("toms748", f, a, b, 0, options, 0, false, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result toms748Detail(Function f, double a, double b, Options options) {
        return toms748(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result chandrupatla(Function f, double a, double b, Options options) {
        return (Result) solve("chandrupatla", f, a, b, 0, options, 0, false, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result chandrupatlaDetail(Function f, double a, double b, Options options) {
        return chandrupatla(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result itp(Function f, double a, double b, Options options) {
        return (Result) solve("itp", f, a, b, 0, options, 0, false, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result itpDetail(Function f, double a, double b, Options options) {
        return itp(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result ridders(Function f, double a, double b, Options options) {
        return (Result) solve("ridders", f, a, b, 0, options, 0, false, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result riddersDetail(Function f, double a, double b, Options options) {
        return ridders(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result newton(DerivativeFunction f, double a, double b, double x0, Options options) {
        return (Result) solve("newton", f, a, b, x0, options, 0, false, 1, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result newtonDetail(DerivativeFunction f, double a, double b, double x0, Options options) {
        return newton(f, a, b, x0, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result halley(DerivativeFunction f, double a, double b, double x0, Options options) {
        return (Result) solve("halley", f, a, b, x0, options, 0, false, 2, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Result halleyDetail(DerivativeFunction f, double a, double b, double x0, Options options) {
        return halley(f, a, b, x0, options);
    }

    /** Expand an interval about its centre.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param factor dimensionless expansion factor greater than one
     *
     * @param maxSteps maximum expansion count
     *
     * @return expanded bracket
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Bracket expandBracket(Function f, double a, double b, double factor, long maxSteps) {
        return (Bracket) solve("expand_bracket", f, a, b, factor, null, maxSteps, false, 0, true);
    }

    /** Expand an interval about its centre.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param factor dimensionless expansion factor greater than one
     *
     * @param maxSteps maximum expansion count
     *
     * @return expanded bracket
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static Bracket expandBracketDetail(Function f, double a, double b, double factor, long maxSteps) {
        return expandBracket(f, a, b, factor, maxSteps);
    }

    /** Read the C default tolerances.
     * @return default options */
    public static OptionsF32 optionsDefaultF32() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            int status = (int) invoke("options_default_f32", FunctionDescriptor.of(I, P), out);
            if (status != 0) throw new AssertionError("C default options failed");
            return new OptionsF32((float) number(out, 0, true), (float) number(out, 4, true),
                    Integer.toUnsignedLong(out.get(I, 8)));
        }
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 bisect(FloatFunction f, float a, float b, OptionsF32 options) {
        return (ResultF32) solve("bisect", f, a, b, 0, options, 0, true, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 bisectDetail(FloatFunction f, float a, float b, OptionsF32 options) {
        return bisect(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 brent(FloatFunction f, float a, float b, OptionsF32 options) {
        return (ResultF32) solve("brent", f, a, b, 0, options, 0, true, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 brentDetail(FloatFunction f, float a, float b, OptionsF32 options) {
        return brent(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 toms748(FloatFunction f, float a, float b, OptionsF32 options) {
        return (ResultF32) solve("toms748", f, a, b, 0, options, 0, true, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 toms748Detail(FloatFunction f, float a, float b, OptionsF32 options) {
        return toms748(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 chandrupatla(FloatFunction f, float a, float b, OptionsF32 options) {
        return (ResultF32) solve("chandrupatla", f, a, b, 0, options, 0, true, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 chandrupatlaDetail(FloatFunction f, float a, float b, OptionsF32 options) {
        return chandrupatla(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 itp(FloatFunction f, float a, float b, OptionsF32 options) {
        return (ResultF32) solve("itp", f, a, b, 0, options, 0, true, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 itpDetail(FloatFunction f, float a, float b, OptionsF32 options) {
        return itp(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 ridders(FloatFunction f, float a, float b, OptionsF32 options) {
        return (ResultF32) solve("ridders", f, a, b, 0, options, 0, true, 0, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 riddersDetail(FloatFunction f, float a, float b, OptionsF32 options) {
        return ridders(f, a, b, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 newton(FloatDerivativeFunction f, float a, float b, float x0, OptionsF32 options) {
        return (ResultF32) solve("newton", f, a, b, x0, options, 0, true, 1, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 newtonDetail(FloatDerivativeFunction f, float a, float b, float x0, OptionsF32 options) {
        return newton(f, a, b, x0, options);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 halley(FloatDerivativeFunction f, float a, float b, float x0, OptionsF32 options) {
        return (ResultF32) solve("halley", f, a, b, x0, options, 0, true, 2, false);
    }

    /** Find a root inside a sign-changing interval.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param x0 initial estimate in input units
     *
     * @param options tolerances and iteration count
     *
     * @return root, value, interval and counts
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static ResultF32 halleyDetail(FloatDerivativeFunction f, float a, float b, float x0, OptionsF32 options) {
        return halley(f, a, b, x0, options);
    }

    /** Expand an interval about its centre.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param factor dimensionless expansion factor greater than one
     *
     * @param maxSteps maximum expansion count
     *
     * @return expanded bracket
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static BracketF32 expandBracket(FloatFunction f, float a, float b, float factor, long maxSteps) {
        return (BracketF32) solve("expand_bracket", f, a, b, factor, null, maxSteps, true, 0, true);
    }

    /** Expand an interval about its centre.
     *
     * @param f synchronous function callback
     *
     * @param a first endpoint in input units
     *
     * @param b second endpoint in input units
     *
     * @param factor dimensionless expansion factor greater than one
     *
     * @param maxSteps maximum expansion count
     *
     * @return expanded bracket
     * @throws RootsException if the C library rejects the input or cannot converge
     */
    public static BracketF32 expandBracketDetail(FloatFunction f, float a, float b, float factor, long maxSteps) {
        return expandBracket(f, a, b, factor, maxSteps);
    }


    /** Largest number of unknowns of a system. */
    public static final int MAX_UNKNOWNS = 50;
    /** Why a system run ended without an error. */
    public enum SystemStop {
        /** The largest residual is at or below fTol. */ RESIDUAL,
        /** The step is at or below xTol and the residual is small. */ STEP,
        /** No progress: a local minimum of the residual, perhaps no root. */ NO_PROGRESS,
        /** The limit of function calls was reached. */ EVALUATION_LIMIT
    }
    /** Options of the double system solvers; scale and step are null or hold n values above 0.
     * @param fTol residual tolerance
     * @param xTol step tolerance
     * @param maxEvals limit of function calls
     * @param scale null or n scales
     * @param step null or n difference steps */
    public record SystemOptions(double fTol, double xTol, long maxEvals, double[] scale, double[] step) {}
    /** Options of the float system solvers.
     * @param fTol residual tolerance
     * @param xTol step tolerance
     * @param maxEvals limit of function calls
     * @param scale null or n scales
     * @param step null or n difference steps */
    public record SystemOptionsF32(float fTol, float xTol, long maxEvals, float[] scale, float[] step) {}
    /** Root and counters of a double system run.
     * @param x the root
     * @param f the residual at the root
     * @param stop stop reason
     * @param residual largest residual
     * @param condition condition estimate of the Jacobian
     * @param iterations steps
     * @param evaluations calls of the function
     * @param jacobianEvaluations calls of the Jacobian */
    public record SystemRoot(double[] x, double[] f, SystemStop stop, double residual, double condition,
            long iterations, long evaluations, long jacobianEvaluations) {}
    /** Root and counters of a float system run.
     * @param x the root
     * @param f the residual at the root
     * @param stop stop reason
     * @param residual largest residual
     * @param condition condition estimate of the Jacobian
     * @param iterations steps
     * @param evaluations calls of the function
     * @param jacobianEvaluations calls of the Jacobian */
    public record SystemRootF32(float[] x, float[] f, SystemStop stop, float residual, float condition,
            long iterations, long evaluations, long jacobianEvaluations) {}
    /** System callback: reads x, writes n residuals (or the row-major n*n Jacobian) to out; false refuses the point. */
    @FunctionalInterface
    public interface SystemFunction {
        /** Evaluate.
         * @param x the point
         * @param out residuals or Jacobian
         * @return false to refuse the point */
        boolean apply(double[] x, double[] out);
    }
    /** Float form of {@link SystemFunction}. */
    @FunctionalInterface
    public interface SystemFunctionF32 {
        /** Evaluate.
         * @param x the point
         * @param out residuals or Jacobian
         * @return false to refuse the point */
        boolean apply(float[] x, float[] out);
    }

    private static final class SystemCallback {
        final int n; final boolean single; final Object f; final Object jac; Throwable failure;
        SystemCallback(int n, boolean single, Object f, Object jac) {
            this.n = n; this.single = single; this.f = Objects.requireNonNull(f); this.jac = jac;
        }
        int residual(MemorySegment x, MemorySegment out, MemorySegment ctx) { return run(f, n, x, out); }
        int jacobian(MemorySegment x, MemorySegment out, MemorySegment ctx) { return run(jac, n * n, x, out); }
        @SuppressWarnings("unchecked")
        private int run(Object fn, int outLen, MemorySegment x, MemorySegment out) {
            if (failure != null) return 0;
            try {
                int w = single ? 4 : 8;
                MemorySegment xs = x.reinterpret((long) n * w), os = out.reinterpret((long) outLen * w);
                boolean ok;
                if (single) {
                    float[] xv = new float[n], ov = new float[outLen];
                    MemorySegment.copy(xs, F, 0, xv, 0, n);
                    ok = ((SystemFunctionF32) fn).apply(xv, ov);
                    if (ok) MemorySegment.copy(ov, 0, os, F, 0, outLen);
                } else {
                    double[] xv = new double[n], ov = new double[outLen];
                    MemorySegment.copy(xs, D, 0, xv, 0, n);
                    ok = ((SystemFunction) fn).apply(xv, ov);
                    if (ok) MemorySegment.copy(ov, 0, os, D, 0, outLen);
                }
                return ok ? 1 : 0;
            } catch (Throwable e) { failure = e; return 0; }
        }
        MemorySegment stub(Arena arena, String name) {
            FunctionDescriptor d = FunctionDescriptor.of(I, P, P, P);
            try {
                MethodHandle h = MethodHandles.lookup().findVirtual(SystemCallback.class, name, d.toMethodType()).bindTo(this);
                return LINKER.upcallStub(h, d, arena);
            } catch (NoSuchMethodException | IllegalAccessException e) { throw new AssertionError(e); }
        }
        void rethrow() {
            if (failure instanceof RuntimeException e) throw e;
            if (failure instanceof Error e) throw e;
            if (failure != null) throw new AssertionError(failure);
        }
    }

    private static MemorySegment sysArray(Arena arena, double[] v, int n, boolean single, String what) {
        if (v == null) return MemorySegment.NULL;
        if (v.length != n) throw new IllegalArgumentException(what + " must hold n values");
        MemorySegment m = arena.allocate((long) n * (single ? 4 : 8), 8);
        for (int i = 0; i < n; i++) put(m, (long) i * (single ? 4 : 8), v[i], single);
        return m;
    }
    private static double[] widen(float[] v) {
        if (v == null) return null;
        double[] r = new double[v.length];
        for (int i = 0; i < v.length; i++) r[i] = v[i];
        return r;
    }
    private static float[] narrow(double[] v) {
        float[] r = new float[v.length];
        for (int i = 0; i < v.length; i++) r[i] = (float) v[i];
        return r;
    }

    private static Object solveSystemNative(Object f, Object jac, double[] x0, double fTol, double xTol, long maxEvals,
            double[] scale, double[] step, boolean single) {
        Objects.requireNonNull(x0);
        int n = x0.length;
        int w = single ? 4 : 8;
        try (Arena arena = Arena.ofConfined()) {
            var callback = new SystemCallback(n, single, f, jac);
            int workLen = n >= 1 && n <= MAX_UNKNOWNS ? 2 * n * n + 11 * n : 0;
            MemorySegment x = arena.allocate(Math.max(1, n) * (long) w, 8);
            MemorySegment fx = arena.allocate(Math.max(1, n) * (long) w, 8);
            MemorySegment work = arena.allocate(Math.max(1, workLen) * (long) w, 8);
            for (int i = 0; i < n; i++) put(x, (long) i * w, x0[i], single);
            MemorySegment opts = arena.allocate(40, 8);
            put(opts, 0, fTol, single); put(opts, w, xTol, single); opts.set(I, 2L * w, count(maxEvals));
            opts.set(P, single ? 16 : 24, sysArray(arena, scale, n, single, "scale"));
            opts.set(P, single ? 24 : 32, sysArray(arena, step, n, single, "step"));
            MemorySegment out = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(120, 8);
            List<MemoryLayout> types = new ArrayList<>(List.of(P));
            List<Object> args = new ArrayList<>(List.of(callback.stub(arena, "residual")));
            if (jac != null) { types.add(P); args.add(callback.stub(arena, "jacobian")); }
            types.addAll(List.of(P, I, P, P, P, P, I, P, P));
            args.addAll(List.of(MemorySegment.NULL, n, x, fx, opts, work, workLen, out, detail));
            int status = (int) invoke("solve_system" + (jac != null ? "_with_jacobian" : "") + (single ? "_f32" : ""),
                    FunctionDescriptor.of(I, types.toArray(MemoryLayout[]::new)), args.toArray());
            callback.rethrow();
            check(status, detail, single);
            double[] rx = new double[n], rf = new double[n];
            for (int i = 0; i < n; i++) { rx[i] = number(x, (long) i * w, single); rf[i] = number(fx, (long) i * w, single); }
            SystemStop stop = SystemStop.values()[out.get(I, 2L * w + 12) - 1];
            double residual = number(out, 0, single), condition = number(out, w, single);
            long it = Integer.toUnsignedLong(out.get(I, 2L * w)), ev = Integer.toUnsignedLong(out.get(I, 2L * w + 4));
            long je = Integer.toUnsignedLong(out.get(I, 2L * w + 8));
            return single ? new SystemRootF32(narrow(rx), narrow(rf), stop, (float) residual, (float) condition, it, ev, je)
                    : new SystemRoot(rx, rf, stop, residual, condition, it, ev, je);
        }
    }

    /** Work length 2 n^2 + 11 n, or 0 for n outside 1 to 50.
     * @param n number of unknowns
     * @return numbers the solver needs */
    public static long systemWorkLen(int n) {
        return Integer.toUnsignedLong((int) invoke("system_work_len", FunctionDescriptor.of(I, I), n));
    }
    /** Read the C default system options.
     * @return default options with no scale and no step */
    public static SystemOptions systemOptionsDefault() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(40, 8);
            if ((int) invoke("system_options_default", FunctionDescriptor.of(I, P), o) != 0) throw new AssertionError("C default options failed");
            return new SystemOptions(o.get(D, 0), o.get(D, 8), Integer.toUnsignedLong(o.get(I, 16)), null, null);
        }
    }
    /** Read the C default float system options.
     * @return default options with no scale and no step */
    public static SystemOptionsF32 systemOptionsDefaultF32() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(40, 8);
            if ((int) invoke("system_options_default_f32", FunctionDescriptor.of(I, P), o) != 0) throw new AssertionError("C default options failed");
            return new SystemOptionsF32(o.get(F, 0), o.get(F, 4), Integer.toUnsignedLong(o.get(I, 8)), null, null);
        }
    }
    /** Solve F(x) = 0 with a difference Jacobian.
     * @param f residual function
     * @param x0 start point, n values (n from 1 to 50)
     * @param options tolerances
     * @return root, residual and counters
     * @throws RootsException if the C library rejects the input or a point is refused */
    public static SystemRoot solveSystem(SystemFunction f, double[] x0, SystemOptions options) {
        return (SystemRoot) solveSystemNative(f, null, x0, options.fTol(), options.xTol(), options.maxEvals(),
                options.scale(), options.step(), false);
    }
    /** Solve F(x) = 0 with the Jacobian of the caller (row-major, out[i*n+j] = dF_i/dx_j).
     * @param f residual function
     * @param jac Jacobian function
     * @param x0 start point, n values (n from 1 to 50)
     * @param options tolerances
     * @return root, residual and counters
     * @throws RootsException if the C library rejects the input or a point is refused */
    public static SystemRoot solveSystemWithJacobian(SystemFunction f, SystemFunction jac, double[] x0, SystemOptions options) {
        return (SystemRoot) solveSystemNative(f, Objects.requireNonNull(jac), x0, options.fTol(), options.xTol(),
                options.maxEvals(), options.scale(), options.step(), false);
    }
    /** Float form of solveSystem.
     * @param f residual function
     * @param x0 start point, n values (n from 1 to 50)
     * @param options tolerances
     * @return root, residual and counters
     * @throws RootsException if the C library rejects the input or a point is refused */
    public static SystemRootF32 solveSystem(SystemFunctionF32 f, float[] x0, SystemOptionsF32 options) {
        return (SystemRootF32) solveSystemNative(f, null, widen(x0), options.fTol(), options.xTol(), options.maxEvals(),
                widen(options.scale()), widen(options.step()), true);
    }
    /** Float form of solveSystemWithJacobian.
     * @param f residual function
     * @param jac Jacobian function
     * @param x0 start point, n values (n from 1 to 50)
     * @param options tolerances
     * @return root, residual and counters
     * @throws RootsException if the C library rejects the input or a point is refused */
    public static SystemRootF32 solveSystemWithJacobian(SystemFunctionF32 f, SystemFunctionF32 jac, float[] x0,
            SystemOptionsF32 options) {
        return (SystemRootF32) solveSystemNative(f, Objects.requireNonNull(jac), widen(x0), options.fTol(), options.xTol(),
                options.maxEvals(), widen(options.scale()), widen(options.step()), true);
    }

    /** Read the native version.
     * @return nonempty version string */
    public static String version() {
        return ((MemorySegment) invoke("version", FunctionDescriptor.of(P))).reinterpret(256).getString(0);
    }
    /** A root with real and imaginary parts, from the double functions.
     *
     * @param re real part
     *
     * @param im imaginary part
     */
    public record Complex(double re, double im) {}

    /** A root with real and imaginary parts, from the float functions.
     *
     * @param re real part
     *
     * @param im imaginary part
     */
    public record ComplexF32(float re, float im) {}

    private static MemorySegment values(Arena arena, double[] data, boolean single) {
        MemorySegment s = arena.allocate(Math.max(1L, data.length) * (single ? 4L : 8L), 8);
        for (int k = 0; k < data.length; k++) put(s, (long) k * (single ? 4 : 8), data[k], single);
        return s;
    }

    private static double[] read(MemorySegment s, int n, boolean single) {
        double[] r = new double[n];
        for (int k = 0; k < n; k++) r[k] = number(s, (long) k * (single ? 4 : 8), single);
        return r;
    }

    private static Object pairs(MemorySegment re, MemorySegment im, int n, boolean single) {
        double[] a = read(re, n, single), b = read(im, n, single);
        if (single) {
            ComplexF32[] r = new ComplexF32[n];
            for (int k = 0; k < n; k++) r[k] = new ComplexF32((float) a[k], (float) b[k]);
            return r;
        }
        Complex[] r = new Complex[n];
        for (int k = 0; k < n; k++) r[k] = new Complex(a[k], b[k]);
        return r;
    }

    private static Object smallRoots(String name, double[] in, boolean single) {
        try (Arena arena = Arena.ofConfined()) {
            int n = in.length - 1;
            MemorySegment re = arena.allocate(8L * n, 8), im = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(120, 8);
            MemoryLayout t = single ? F : D;
            List<MemoryLayout> types = new ArrayList<>();
            List<Object> args = new ArrayList<>();
            for (double v : in) { types.add(t); args.add(scalar(v, single)); }
            types.addAll(List.of(P, P, P)); args.add(re); args.add(im); args.add(detail);
            int status = (int) invoke(name + (single ? "_f32" : ""),
                    FunctionDescriptor.of(I, types.toArray(MemoryLayout[]::new)), args.toArray());
            check(status, detail, single);
            return pairs(re, im, n, single);
        }
    }

    private static Object polynomialRoots(double[] c, long maxIter, boolean single) {
        Objects.requireNonNull(c);
        try (Arena arena = Arena.ofConfined()) {
            int n = Math.max(c.length - 1, 0);
            long workLen = polynomialWorkLen(n);
            MemorySegment coefficients = values(arena, c, single);
            MemorySegment re = arena.allocate(Math.max(8L * n, 1), 8), im = arena.allocate(Math.max(8L * n, 1), 8);
            MemorySegment work = arena.allocate(Math.max(8L * workLen, 1), 8);
            MemorySegment detail = arena.allocate(120, 8);
            int status = (int) invoke("polynomial" + (single ? "_f32" : ""),
                    FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P, P, P, ValueLayout.JAVA_LONG, I, P, P),
                    coefficients, (long) c.length, re, im, work, workLen, count(maxIter), MemorySegment.NULL, detail);
            check(status, detail, single);
            return pairs(re, im, n, single);
        }
    }

    private static double[] polynomialBounds(double[] c, double[] re, double[] im, boolean single) {
        Objects.requireNonNull(c);
        if (re.length != im.length) throw new IllegalArgumentException("re and im differ in length");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment errors = arena.allocate(Math.max(8L * re.length, 1), 8);
            MemorySegment detail = arena.allocate(120, 8);
            int status = (int) invoke("polynomial_errors" + (single ? "_f32" : ""),
                    FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P, P, P, P),
                    values(arena, c, single), (long) c.length, values(arena, re, single), values(arena, im, single),
                    errors, detail);
            check(status, detail, single);
            return read(errors, re.length, single);
        }
    }

    /** Roots of a x^2 + b x + c. It throws RootsException when a is 0 or an input is not finite.
     *
     * @param a coefficient of x^2
     *
     * @param b coefficient of x
     *
     * @param c constant term
     *
     * @return the 2 roots
     */
    public static Complex[] quadratic(double a, double b, double c) {
        return (Complex[]) smallRoots("quadratic", new double[] {a, b, c}, false);
    }

    /** Roots of a x^2 + b x + c, in float.
     *
     * @param a coefficient of x^2
     *
     * @param b coefficient of x
     *
     * @param c constant term
     *
     * @return the 2 roots
     */
    public static ComplexF32[] quadratic(float a, float b, float c) {
        return (ComplexF32[]) smallRoots("quadratic", new double[] {a, b, c}, true);
    }

    /** Roots of a x^3 + b x^2 + c x + d. It throws RootsException when a is 0 or an input is not finite.
     *
     * @param a coefficient of x^3
     *
     * @param b coefficient of x^2
     *
     * @param c coefficient of x
     *
     * @param d constant term
     *
     * @return the 3 roots
     */
    public static Complex[] cubic(double a, double b, double c, double d) {
        return (Complex[]) smallRoots("cubic", new double[] {a, b, c, d}, false);
    }

    /** Roots of a x^3 + b x^2 + c x + d, in float.
     *
     * @param a coefficient of x^3
     *
     * @param b coefficient of x^2
     *
     * @param c coefficient of x
     *
     * @param d constant term
     *
     * @return the 3 roots
     */
    public static ComplexF32[] cubic(float a, float b, float c, float d) {
        return (ComplexF32[]) smallRoots("cubic", new double[] {a, b, c, d}, true);
    }

    /** All roots of a polynomial. The constant term comes first. It throws RootsException
     * (ITERATION_LIMIT) when maxIter sweeps are not enough.
     *
     * @param coefficients constant term first, at least 2 values, finite, last not 0
     *
     * @param maxIter largest number of sweeps, 1 or more (100 is the default)
     *
     * @return the roots, length coefficients.length - 1
     */
    public static Complex[] polynomial(double[] coefficients, long maxIter) {
        return (Complex[]) polynomialRoots(coefficients, maxIter, false);
    }

    /** All roots of a polynomial, in float.
     *
     * @param coefficients constant term first, at least 2 values, finite, last not 0
     *
     * @param maxIter largest number of sweeps, 1 or more (100 is the default)
     *
     * @return the roots, length coefficients.length - 1
     */
    public static ComplexF32[] polynomial(float[] coefficients, long maxIter) {
        return (ComplexF32[]) polynomialRoots(widen(coefficients), maxIter, true);
    }

    /** For each given root, a bound of the distance to the nearest true root.
     *
     * @param coefficients constant term first
     *
     * @param roots the roots, length coefficients.length - 1
     *
     * @return one bound per root
     */
    public static double[] polynomialErrors(double[] coefficients, Complex[] roots) {
        double[] re = new double[roots.length], im = new double[roots.length];
        for (int k = 0; k < roots.length; k++) { re[k] = roots[k].re(); im[k] = roots[k].im(); }
        return polynomialBounds(coefficients, re, im, false);
    }

    /** For each given root, a bound of the distance to the nearest true root, in float.
     *
     * @param coefficients constant term first
     *
     * @param roots the roots, length coefficients.length - 1
     *
     * @return one bound per root
     */
    public static float[] polynomialErrors(float[] coefficients, ComplexF32[] roots) {
        double[] re = new double[roots.length], im = new double[roots.length];
        for (int k = 0; k < roots.length; k++) { re[k] = roots[k].re(); im[k] = roots[k].im(); }
        double[] r = polynomialBounds(widen(coefficients), re, im, true);
        float[] out = new float[r.length];
        for (int k = 0; k < r.length; k++) out[k] = (float) r[k];
        return out;
    }

    /** Length in elements of the work buffer for a polynomial of the given degree.
     *
     * @param degree the degree
     *
     * @return the work length
     */
    public static long polynomialWorkLen(long degree) {
        return (long) invoke("polynomial_work_len", FunctionDescriptor.of(ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG), degree);
    }
    /** Read a native status name.
     * @param kind error kind
     * @return native name */
    public static String statusName(ErrorKind kind) {
        return ((MemorySegment) invoke("status_name", FunctionDescriptor.of(P, I),
                Objects.requireNonNull(kind).ordinal())).reinterpret(256).getString(0);
    }

    /** A refined real root and the width of its bracket.
     *
     * @param root root in input units
     * @param width bracket width in input units
     */
    public record RefinedRoot(double root, double width) {}
    /** An isolating interval (lo, hi].
     *
     * @param lo lower end, excluded
     * @param hi upper end, included
     */
    public record Interval(double lo, double hi) {}

    private static final long DETAIL_SIZE = 128;
    private static final int MAX_ROOTS = 31;

    private static MemorySegment longs(Arena arena, long[] c) {
        return arena.allocateFrom(ValueLayout.JAVA_LONG, c);
    }
    private static long countOne(String name, long[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), out = arena.allocate(8, 8);
            int status = (int) invoke(name, FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P, P),
                    longs(arena, c), (long) c.length, out, detail);
            check(status, detail, false);
            return out.get(ValueLayout.JAVA_INT, 0) & 0xffff_ffffL;
        }
    }
    private static RefinedRoot[] refined(MemorySegment out, long n) {
        RefinedRoot[] r = new RefinedRoot[(int) n];
        for (int i = 0; i < r.length; i++) r[i] = new RefinedRoot(out.get(D, 16L * i), out.get(D, 16L * i + 8));
        return r;
    }

    /** Count the distinct real roots of a polynomial. The coefficients start with the constant term; degree 30 at most.
     * @param c integer coefficients
     * @return the count
     * @throws RootsException for invalid input, or OVERFLOW when the exact arithmetic overflows
     */
    public static int countRealRoots(long[] c) { return (int) countOne("count_real_roots", c); }
    /** Count the distinct positive real roots.
     * @param c integer coefficients, constant term first
     * @return the count
     * @throws RootsException for invalid input or overflow
     */
    public static int countPositiveRoots(long[] c) { return (int) countOne("count_positive_roots", c); }
    /** Count the distinct negative real roots.
     * @param c integer coefficients, constant term first
     * @return the count
     * @throws RootsException for invalid input or overflow
     */
    public static int countNegativeRoots(long[] c) { return (int) countOne("count_negative_roots", c); }
    /** Count the sign changes of the coefficients.
     * @param c integer coefficients, constant term first
     * @return the count
     * @throws RootsException for invalid input
     */
    public static int signChanges(long[] c) { return (int) countOne("sign_changes", c); }
    /** Tell whether the polynomial has a multiple root.
     * @param c integer coefficients, constant term first
     * @return true for a multiple root
     * @throws RootsException for invalid input or overflow
     */
    public static boolean hasMultipleRoot(long[] c) { return countOne("has_multiple_root", c) != 0; }
    /** Bound B so that every real root lies in [-B, B].
     * @param c integer coefficients, constant term first
     * @return the bound, in input units
     * @throws RootsException for invalid input or overflow
     */
    public static double rootBound(long[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), out = arena.allocate(8, 8);
            int status = (int) invoke("root_bound", FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P, P),
                    longs(arena, c), (long) c.length, out, detail);
            check(status, detail, false);
            return out.get(D, 0);
        }
    }
    /** Count the distinct real roots of num/den.
     * @param num numerator coefficients, constant term first
     * @param den denominator coefficients, constant term first
     * @return the count
     * @throws RootsException for invalid input or overflow
     */
    public static int countRealRootsRational(long[] num, long[] den) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), out = arena.allocate(8, 8);
            int status = (int) invoke("count_real_roots_rational",
                    FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P, ValueLayout.JAVA_LONG, P, P),
                    longs(arena, num), (long) num.length, longs(arena, den), (long) den.length, out, detail);
            check(status, detail, false);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }
    /** Count the distinct real roots in (a, b] with a = aNum/aDen and b = bNum/bDen.
     * @param c integer coefficients, constant term first
     * @param aNum numerator of a
     * @param aDen denominator of a
     * @param bNum numerator of b
     * @param bDen denominator of b
     * @return the count
     * @throws RootsException for invalid input or overflow
     */
    public static int countRealRootsIn(long[] c, long aNum, long aDen, long bNum, long bDen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), out = arena.allocate(8, 8);
            int status = (int) invoke("count_real_roots_in", FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG,
                    ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, P, P),
                    longs(arena, c), (long) c.length, aNum, aDen, bNum, bDen, out, detail);
            check(status, detail, false);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }
    /** Count the distinct real roots of num/den in (a, b].
     * @param num numerator coefficients, constant term first
     * @param den denominator coefficients, constant term first
     * @param aNum numerator of a
     * @param aDen denominator of a
     * @param bNum numerator of b
     * @param bDen denominator of b
     * @return the count
     * @throws RootsException for invalid input or overflow
     */
    public static int countRealRootsInRational(long[] num, long[] den, long aNum, long aDen, long bNum, long bDen) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), out = arena.allocate(8, 8);
            int status = (int) invoke("count_real_roots_in_rational", FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG,
                    P, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
                    ValueLayout.JAVA_LONG, P, P),
                    longs(arena, num), (long) num.length, longs(arena, den), (long) den.length,
                    aNum, aDen, bNum, bDen, out, detail);
            check(status, detail, false);
            return out.get(ValueLayout.JAVA_INT, 0);
        }
    }
    /** Isolate the distinct real roots: one interval (lo, hi] for each root, in increasing order.
     * @param c integer coefficients, constant term first
     * @return the intervals
     * @throws RootsException for invalid input or overflow
     */
    public static Interval[] isolateRealRoots(long[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), pairs = arena.allocate(16L * MAX_ROOTS, 8),
                    count = arena.allocate(8, 8);
            int status = (int) invoke("isolate_real_roots", FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P,
                    ValueLayout.JAVA_LONG, P, P), longs(arena, c), (long) c.length, pairs, (long) MAX_ROOTS, count, detail);
            check(status, detail, false);
            Interval[] r = new Interval[(int) count.get(ValueLayout.JAVA_LONG, 0)];
            for (int i = 0; i < r.length; i++) r[i] = new Interval(pairs.get(D, 16L * i), pairs.get(D, 16L * i + 8));
            return r;
        }
    }
    /** Refine isolating intervals.
     * @param c integer coefficients, constant term first
     * @param intervals intervals from isolateRealRoots
     * @param tolerance relative tolerance
     * @return the roots with the bracket widths
     * @throws RootsException for invalid input or overflow
     */
    public static RefinedRoot[] refineRealRoots(long[] c, Interval[] intervals, double tolerance) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), count = arena.allocate(8, 8);
            int m = intervals.length, cap = Math.max(m, 1);
            MemorySegment pairs = arena.allocate(16L * cap, 8), out = arena.allocate(16L * cap, 8);
            for (int i = 0; i < m; i++) {
                pairs.set(D, 16L * i, intervals[i].lo());
                pairs.set(D, 16L * i + 8, intervals[i].hi());
            }
            int status = (int) invoke("refine_real_roots", FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P,
                    ValueLayout.JAVA_LONG, D, P, ValueLayout.JAVA_LONG, P, P),
                    longs(arena, c), (long) c.length, pairs, (long) m, tolerance, out, (long) cap, count, detail);
            check(status, detail, false);
            return refined(out, count.get(ValueLayout.JAVA_LONG, 0));
        }
    }
    /** Find all distinct real roots, in increasing order.
     * @param c integer coefficients, constant term first
     * @return the roots with the bracket widths
     * @throws RootsException for invalid input or overflow
     */
    public static RefinedRoot[] realRoots(long[] c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 8), count = arena.allocate(8, 8),
                    out = arena.allocate(16L * MAX_ROOTS, 8);
            int status = (int) invoke("real_roots", FunctionDescriptor.of(I, P, ValueLayout.JAVA_LONG, P,
                    ValueLayout.JAVA_LONG, P, P), longs(arena, c), (long) c.length, out, (long) MAX_ROOTS, count, detail);
            check(status, detail, false);
            return refined(out, count.get(ValueLayout.JAVA_LONG, 0));
        }
    }
}
