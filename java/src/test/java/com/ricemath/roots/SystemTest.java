package com.ricemath.roots;

import java.nio.file.*;
import java.util.*;

/** Replay the shared system reference file and test one invalid input. */
public final class SystemTest {
    private SystemTest() {}
    private static void require(boolean ok, String message) { if (!ok) throw new AssertionError(message); }
    private static double[] column(String name, int col) throws Exception {
        for (String line : Files.readAllLines(Path.of("tests/systems_data/systems.tsv"))) {
            String[] c = line.split("\t");
            if (!c[0].equals(name)) continue;
            return Arrays.stream(c[col].split(";")).filter(s -> !s.isEmpty()).mapToDouble(Double::parseDouble).toArray();
        }
        throw new AssertionError(name);
    }
    private static boolean close(double[] a, double[] b, double tol) {
        for (int i = 0; i < a.length; i++) if (Math.abs(a[i] - b[i]) >= tol) return false;
        return a.length == b.length;
    }
    /** Run the checks.
     * @param args unused
     * @throws Exception on a failed check */
    public static void main(String[] args) throws Exception {
        var o = Roots.systemOptionsDefault();
        require(o.maxEvals() > 0 && o.fTol() > 0, "default options");
        require(Roots.systemWorkLen(2) == 30 && Roots.systemWorkLen(0) == 0, "work length");
        double[] start = column("rosenbrock", 2), root = column("rosenbrock", 4);
        Roots.SystemFunction f = (x, out) -> { out[0] = 10 * (x[1] - x[0] * x[0]); out[1] = 1 - x[0]; return true; };
        Roots.SystemFunction jac = (x, out) -> { out[0] = -20 * x[0]; out[1] = 10; out[2] = -1; out[3] = 0; return true; };
        var plain = Roots.solveSystem(f, start, o);
        var with = Roots.solveSystemWithJacobian(f, jac, start, o);
        require(close(plain.x(), root, 1e-9), "rosenbrock");
        require(close(with.x(), root, 1e-9) && with.jacobianEvaluations() > 0, "rosenbrock jacobian");
        double[] c64 = column("circle_hyperbola", 4), s0 = column("circle_hyperbola", 2);
        float[] s32 = new float[2];
        for (int i = 0; i < 2; i++) s32[i] = (float) s0[i];
        Roots.SystemFunctionF32 g = (x, out) -> { out[0] = x[0] * x[0] + x[1] * x[1] - 4f; out[1] = x[0] * x[1] - 1f; return true; };
        var r32 = Roots.solveSystem(g, s32, Roots.systemOptionsDefaultF32());
        for (int i = 0; i < 2; i++) require(Math.abs(r32.x()[i] - c64[i]) < 1e-3, "circle f32");
        Roots.SystemFunctionF32 gj = (x, out) -> { out[0] = 2 * x[0]; out[1] = 2 * x[1]; out[2] = x[1]; out[3] = x[0]; return true; };
        var j32 = Roots.solveSystemWithJacobian(g, gj, s32, Roots.systemOptionsDefaultF32());
        for (int i = 0; i < 2; i++) require(Math.abs(j32.x()[i] - c64[i]) < 1e-3, "circle f32 jacobian");
        try { Roots.solveSystem((x, out) -> false, new double[] {1, 1}, o); require(false, "refusal"); }
        catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.INVALID_INPUT, "refusal kind"); }
        try { Roots.solveSystem(f, new double[0], o); require(false, "n = 0"); }
        catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.INVALID_INPUT, "n = 0 kind"); }
        try { Roots.solveSystem((x, out) -> { throw new ArithmeticException("callback"); }, new double[] {1, 1}, o); require(false, "exception"); }
        catch (ArithmeticException e) { require(e.getMessage().equals("callback"), "exception kept"); }
        System.out.println("Java systems: reference file replayed, invalid input and callback exception tested");
    }
}
