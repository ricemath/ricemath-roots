package com.ricemath.roots;

import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

/** Plain Java binding checks; run from the repository root. */
public final class BindingTest {
    private BindingTest() {}
    private static void check(boolean ok, Object context) { if (!ok) throw new AssertionError(context); }
    private static void solve() {
        var result = Roots.brent(x -> x * x - 2, 0.0, 2.0, Roots.optionsDefault());
        check(Math.abs(result.root() - Math.sqrt(2)) <= 2e-12, result);
        check(result.lo() <= result.root() && result.root() <= result.hi(), result);
        check(result.evaluations() > 0, result);
    }
    private static Roots.RootsException error(Runnable run, Roots.ErrorKind kind) {
        try { run.run(); throw new AssertionError("expected " + kind); }
        catch (Roots.RootsException e) {
            check(e.kind == kind && e.getMessage().contains(kind.name()), e);
            for (String field : List.of("x=", "value=", "lo=", "hi=", "fLo=", "fHi=", "reason=")) {
                check(e.getMessage().contains(field), field);
            }
            return e;
        }
    }
    private static void errors() {
        var o = Roots.optionsDefault();
        var bad = error(() -> Roots.brent(x -> x*x+1, -1.0, 1.0, o), Roots.ErrorKind.NO_SIGN_CHANGE);
        check(bad.lo == -1 && bad.hi == 1 && bad.fLo == 2 && bad.fHi == 2, bad);
        check(Double.isNaN(bad.x) && Double.isNaN(bad.value), bad);
        var invalid = error(() -> Roots.bisect(x -> x, -1.0, 1.0, new Roots.Options(-1, 0, 100)), Roots.ErrorKind.INVALID_INPUT);
        check(!invalid.reason.isEmpty(), invalid);
        var finite = error(() -> Roots.bisect(x -> Double.NaN, 0.0, 2.0, o), Roots.ErrorKind.NON_FINITE_VALUE);
        check(finite.x == 0 && Double.isNaN(finite.value), finite);
        var limit = error(() -> Roots.bisect(x -> x*x-2, 0.0, 2.0, new Roots.Options(0, 0, 1)), Roots.ErrorKind.ITERATION_LIMIT);
        check(Double.isFinite(limit.x) && limit.lo <= limit.x && limit.x <= limit.hi, limit);
        var f = error(() -> Roots.brent(x -> x*x+1, -1.0f, 1.0f, Roots.optionsDefaultF32()), Roots.ErrorKind.NO_SIGN_CHANGE);
        check(f.lo == -1 && f.hi == 1 && f.fLo == 2 && f.fHi == 2, f);
        error(() -> Roots.bisect(x -> Float.POSITIVE_INFINITY, 0.0f, 2.0f, Roots.optionsDefaultF32()), Roots.ErrorKind.NON_FINITE_VALUE);
        try { Roots.bisect(x -> x, -1.0, 1.0, new Roots.Options(0, 0, -1)); throw new AssertionError("negative count"); }
        catch (IllegalArgumentException expected) { check(expected.getMessage().contains("uint32"), expected); }
        solve();
    }
    private static void callbacks() {
        var original = new IllegalStateException("callback failure");
        AtomicInteger calls = new AtomicInteger();
        try {
            Roots.brent(x -> { calls.incrementAndGet(); throw original; }, 0.0, 2.0, Roots.optionsDefault());
            throw new AssertionError("callback exception lost");
        } catch (IllegalStateException e) { check(e == original && calls.get() == 1, e); }
        for (boolean single : new boolean[] {false, true}) {
            for (String method : List.of("newton", "halley")) {
                try {
                    if (single) {
                        Roots.FloatDerivativeFunction f = x -> { throw original; };
                        if (method.equals("newton")) Roots.newton(f, 0f, 2f, 1f, Roots.optionsDefaultF32());
                        else Roots.halley(f, 0f, 2f, 1f, Roots.optionsDefaultF32());
                    } else {
                        Roots.DerivativeFunction f = x -> { throw original; };
                        if (method.equals("newton")) Roots.newton(f, 0d, 2d, 1d, Roots.optionsDefault());
                        else Roots.halley(f, 0d, 2d, 1d, Roots.optionsDefault());
                    }
                    throw new AssertionError("derivative failure lost");
                } catch (IllegalStateException e) { check(e == original, e); }
            }
        }
        var fatal = new AssertionError("callback error");
        try { Roots.bisect(x -> { throw fatal; }, 0f, 2f, Roots.optionsDefaultF32()); throw new AssertionError("lost error"); }
        catch (AssertionError e) { check(e == fatal, e); }
        var nested = Roots.bisect(x -> {
            solve(); return x;
        }, -1.0, 1.0, Roots.optionsDefault());
        check(nested.root() == 0, nested);
    }
    private static void threads() throws Exception {
        try (var executor = Executors.newFixedThreadPool(4)) {
            var barrier = new CyclicBarrier(4);
            List<Callable<Boolean>> jobs = new ArrayList<>();
            for (int i = 0; i < 4; i++) jobs.add(() -> {
                barrier.await(5, TimeUnit.SECONDS);
                for (int j = 0; j < 100; j++) {
                    solve();
                    var r = Roots.halley(x -> new Roots.DerivativesF32(x*x-2, 2*x, 2), 0f, 2f, 1f, Roots.optionsDefaultF32());
                    check(Math.abs(r.root() - Math.sqrt(2)) < 2e-6, r);
                }
                return true;
            });
            for (var future : executor.invokeAll(jobs, 20, TimeUnit.SECONDS)) check(future.get(), future);
        }
    }
    /** Run errors, callbacks, reentrant solves, and four concurrent callers.
     * @param args unused
     * @throws Exception if a thread fails
     */
    public static void main(String[] args) throws Exception {
        solve(); errors(); callbacks(); threads();
        check(!Roots.version().isBlank(), "version");
        for (var kind : Roots.ErrorKind.values()) check(!Roots.statusName(kind).isBlank(), kind);
        System.out.println("Java binding: errors, callbacks, reentrancy and 4 threads OK");
    }
}
