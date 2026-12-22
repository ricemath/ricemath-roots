package com.ricemath.roots;

import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.*;
import java.util.*;

/** Replay the unchanged repository fixtures with the C test catalog callbacks. */
public final class ReplayTest {
    private ReplayTest() {}
    private static final String[] METHODS = {"bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"};
    private static final MethodHandle CATALOG = Roots.nativeFunction("catalog_fd2",
            FunctionDescriptor.ofVoid(ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS,
                    ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
    private static void require(boolean ok, String message) { if (!ok) throw new AssertionError(message); }
    private static Roots.Derivatives evaluate(int index, double x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment context = arena.allocateFrom(ValueLayout.JAVA_INT, index);
            MemorySegment v = arena.allocate(8, 8), d = arena.allocate(8, 8), dd = arena.allocate(8, 8);
            try { CATALOG.invokeExact(x, context, v, d, dd); }
            catch (Throwable e) { throw new AssertionError(e); }
            return new Roots.Derivatives(v.get(ValueLayout.JAVA_DOUBLE, 0), d.get(ValueLayout.JAVA_DOUBLE, 0), dd.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }
    private static Object solve(String method, int index, String[] row, boolean single) throws Exception {
        boolean derivative = method.equals("newton") || method.equals("halley");
        double a = Double.parseDouble(row[3]), b = Double.parseDouble(row[4]);
        double x0 = row[5].equals("-") ? 0 : Double.parseDouble(row[5]);
        Object callback;
        Class<?> callbackType;
        if (single) {
            if (derivative) {
                callbackType = Roots.FloatDerivativeFunction.class;
                callback = (Roots.FloatDerivativeFunction) x -> {
                    var d = evaluate(index, x);
                    return new Roots.DerivativesF32((float) d.value(), (float) d.d1(), (float) d.d2());
                };
            } else {
                callbackType = Roots.FloatFunction.class;
                callback = (Roots.FloatFunction) x -> (float) evaluate(index, x).value();
            }
        } else {
            callbackType = derivative ? Roots.DerivativeFunction.class : Roots.Function.class;
            if (derivative) callback = (Roots.DerivativeFunction) x -> evaluate(index, x);
            else callback = (Roots.Function) x -> evaluate(index, x).value();
        }
        Class<?> t = single ? float.class : double.class;
        Class<?> o = single ? Roots.OptionsF32.class : Roots.Options.class;
        List<Class<?>> types = new ArrayList<>(List.of(callbackType, t, t));
        List<Object> args = new ArrayList<>(List.of(callback, scalar(a, single), scalar(b, single)));
        if (derivative) { types.add(t); args.add(scalar(x0, single)); }
        types.add(o); args.add(single ? Roots.optionsDefaultF32() : Roots.optionsDefault());
        try { return Roots.class.getMethod(method, types.toArray(Class<?>[]::new)).invoke(null, args.toArray()); }
        catch (java.lang.reflect.InvocationTargetException e) { throw new AssertionError(row[0] + " " + method + " " + single, e.getCause()); }
    }
    private static Object scalar(double x, boolean single) {
        if (single) return Float.valueOf((float) x);
        return Double.valueOf(x);
    }
    private static void verify(Object result, int index, String[] row, boolean single, String method) {
        double x, v, lo, hi; long iterations, evaluations; Roots.Stop stop;
        if (result instanceof Roots.Result r) {
            x=r.root(); v=r.value(); lo=r.lo(); hi=r.hi(); iterations=r.iterations(); evaluations=r.evaluations(); stop=r.stop();
        } else {
            var r = (Roots.ResultF32) result;
            x=r.root(); v=r.value(); lo=r.lo(); hi=r.hi(); iterations=r.iterations(); evaluations=r.evaluations(); stop=r.stop();
        }
        String context = row[0] + " " + method + " " + (single ? "f32" : "f64");
        require(Double.isFinite(x) && lo <= x && x <= hi, context + " bracket");
        double expectedValue = evaluate(index, x).value();
        if (single) expectedValue = (float) expectedValue;
        require(Double.doubleToRawLongBits(v) == Double.doubleToRawLongBits(expectedValue), context + " value");
        double width = stop == Roots.Stop.EXACT_ZERO ? 0 : hi - lo;
        if (stop == Roots.Stop.EXACT_ZERO) require(v == 0, context + " exact");
        else {
            double fLo = evaluate(index, lo).value(), fHi = evaluate(index, hi).value();
            if (single) { fLo = (float) fLo; fHi = (float) fHi; }
            require(fLo == 0 || fHi == 0 || Math.copySign(1, fLo) != Math.copySign(1, fHi), context + " sign");
            if (stop == Roots.Stop.TOLERANCE) {
                double tolerance;
                if (single) { var o = Roots.optionsDefaultF32(); tolerance = o.xtol() + o.rtol() * Math.abs((float) x); }
                else { var o = Roots.optionsDefault(); tolerance = o.xtol() + o.rtol() * Math.abs(x); }
                require(width <= tolerance, context + " tolerance");
            } else require(hi == lo || hi == (single ? Math.nextUp((float) lo) : Math.nextUp(lo)), context + " progress");
        }
        double root = Double.parseDouble(row[6]), h = Double.parseDouble(row[10]);
        double slack = 2 * (single ? Math.ulp((float) root) : Math.ulp(root));
        require(Math.abs(x-root) <= width+h+slack, context + " oracle");
        for (int col : new int[] {8, 9}) if (!row[col].equals("-")) {
            double y = Double.parseDouble(row[col]);
            require(Math.abs(x-y) <= width+2*h+8*Math.ulp(1.0)*Math.abs(y)+slack, context + " reference");
        }
        require(iterations <= 100 && evaluations > 0, context + " counts");
    }
    private static String bits(double value, boolean single) {
        return single ? String.format(Locale.ROOT, "%08x", Float.floatToRawIntBits((float) value))
                : String.format(Locale.ROOT, "%016x", Double.doubleToRawLongBits(value));
    }
    private static double fromBits(String value, boolean single) {
        return single ? Float.intBitsToFloat(Integer.parseUnsignedInt(value, 16))
                : Double.longBitsToDouble(Long.parseUnsignedLong(value, 16));
    }
    private static int expansion(String catalog) throws Exception {
        int calls = 0;
        for (String line : Files.readAllLines(Path.of(catalog))) {
            String[] f = line.split("\t");
            if (!f[0].equals("E")) continue;
            boolean single = f[1].equals("f32");
            int index = Integer.parseInt(f[2]), expectedStatus = Integer.parseInt(f[5]);
            double a = fromBits(f[3], single), b = fromBits(f[4], single);
            try {
                double[] values; long evaluations;
                if (single) {
                    var r = Roots.expandBracket(x -> (float) evaluate(index, x).value(), (float) a, (float) b, 2f, 60);
                    values = new double[] {r.lo(), r.hi(), r.fLo(), r.fHi()}; evaluations = r.evaluations();
                    require(r.equals(Roots.expandBracketDetail(x -> (float) evaluate(index, x).value(), (float) a, (float) b, 2f, 60)), "float detail expansion");
                } else {
                    var r = Roots.expandBracket(x -> evaluate(index, x).value(), a, b, 2d, 60);
                    values = new double[] {r.lo(), r.hi(), r.fLo(), r.fHi()}; evaluations = r.evaluations();
                    require(r.equals(Roots.expandBracketDetail(x -> evaluate(index, x).value(), a, b, 2d, 60)), "double detail expansion");
                }
                require(expectedStatus == 0, "unexpected expansion success");
                for (int j = 0; j < 4; j++) require(bits(values[j], single).equals(f[6+j]), "expansion bits " + index);
                require(evaluations == Long.parseLong(f[10]), "expansion evaluations");
            } catch (Roots.RootsException error) {
                require(error.kind.ordinal() == expectedStatus, "expansion error " + index);
            }
            calls++;
        }
        require(calls == 408, "expansion coverage");
        return calls;
    }
    /** Replay both precisions through every applicable solver.
     * @param args path of generated catalog results (used only for catalog indices)
     * @throws Exception on unreadable files or missing Java methods
     */
    public static void main(String[] args) throws Exception {
        Map<String,Integer> indices = new HashMap<>();
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            String[] fields = line.split("\t");
            if (fields[0].equals("P")) indices.put(fields[2], Integer.valueOf(fields[1]));
        }
        require(indices.size() == 204, "catalog size");
        int solves = 0, rows = 0;
        for (boolean single : new boolean[] {false, true}) {
            Path file = Path.of("tests/fixtures/" + (single ? "problems_f32.tsv" : "problems.tsv"));
            for (String line : Files.readAllLines(file)) {
                if (line.startsWith("#") || line.startsWith("id\t")) continue;
                String[] row = line.split("\t");
                Integer index = indices.get(row[0]); require(index != null, row[0]);
                for (String method : METHODS) {
                    if (method.equals("newton") || method.equals("halley")) {
                        if (row[5].equals("-") || !Double.isFinite(evaluate(index, Double.parseDouble(row[5])).d1())) continue;
                    }
                    verify(solve(method, index, row, single), index, row, single, method); solves++;
                }
                rows++;
            }
        }
        require(rows == 397 && solves > 2400, "replay completeness");
        int expansions = expansion(args[0]);
        System.out.println("Java expansion: " + expansions + " C-library reference results agree bit for bit");
        System.out.println("Java replay: " + rows + " fixture rows, " + solves + " solves; properties and both references agree");
    }
}
