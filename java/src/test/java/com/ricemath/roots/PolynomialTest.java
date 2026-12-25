package com.ricemath.roots;

import java.nio.file.*;
import java.util.*;

/** Replay of the polynomial fixture with the Rust tolerance, and one invalid input. */
public final class PolynomialTest {
    private PolynomialTest() {}
    private static final double EPS = Math.ulp(1.0);
    /** Run the checks.
     * @param args unused
     * @throws Exception on an unreadable fixture
     */
    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/fixtures_polynomial/polynomial_roots.tsv"));
        int rows = 0;
        boolean header = true;
        for (String line : lines) {
            if (line.startsWith("#") || line.isEmpty()) continue;
            if (header) { header = false; continue; }
            String[] f = line.split("\t");
            double[] c = Arrays.stream(f[3].split(",")).mapToDouble(Double::parseDouble).toArray();
            String[] want = f[4].split(";");
            String[] kappa = f[5].split(";");
            String[] mult = f[6].split(";");
            List<Roots.Complex> got = new ArrayList<>(Arrays.asList(Roots.polynomial(c, 100)));
            int n = c.length - 1;
            for (int k = 0; k < want.length; k++) {
                String[] w = want[k].split(":");
                double wr = Double.parseDouble(w[0]), wi = Double.parseDouble(w[1]);
                double tol = 16.0 * Math.pow(4.0 * n * EPS * Double.parseDouble(kappa[k]), 1.0 / Integer.parseInt(mult[k]))
                        + 4.0 * EPS * Math.hypot(wr, wi);
                int best = 0;
                double bd = Double.MAX_VALUE;
                for (int j = 0; j < got.size(); j++) {
                    double d = Math.hypot(got.get(j).re() - wr, got.get(j).im() - wi);
                    if (d < bd) { bd = d; best = j; }
                }
                if (bd > tol) throw new AssertionError(f[0] + " root " + k + " distance " + bd);
                got.remove(best);
            }
            rows++;
        }
        if (rows < 10) throw new AssertionError("fixture rows " + rows);
        Roots.Complex[] q = Roots.quadratic(1.0, -3.0, 2.0);
        if (Math.abs(q[0].re() + q[1].re() - 3.0) > 1e-12) throw new AssertionError("quadratic");
        if (Roots.cubic(1.0, -6.0, 11.0, -6.0).length != 3) throw new AssertionError("cubic");
        double[] c = {-2.0, 0.0, 1.0};
        if (Roots.polynomialErrors(c, Roots.polynomial(c, 100)).length != 2) throw new AssertionError("errors");
        float[] cf = {-2.0f, 0.0f, 1.0f};
        if (Roots.polynomialErrors(cf, Roots.polynomial(cf, 100)).length != 2) throw new AssertionError("f32");
        if (Roots.quadratic(1.0f, -3.0f, 2.0f).length != 2 || Roots.cubic(1.0f, -6.0f, 11.0f, -6.0f).length != 3) throw new AssertionError("f32 small");
        if (Roots.polynomialWorkLen(2) <= 0) throw new AssertionError("work len");
        try {
            Roots.quadratic(0.0, 1.0, 1.0);
            throw new AssertionError("no error for a = 0");
        } catch (Roots.RootsException e) {
            if (e.kind != Roots.ErrorKind.INVALID_INPUT) throw new AssertionError(e.kind.toString());
        }
        System.out.println("Java polynomial roots: " + rows + " fixture rows replayed");
    }
}
