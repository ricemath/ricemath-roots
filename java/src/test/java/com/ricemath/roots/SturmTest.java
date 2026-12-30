package com.ricemath.roots;

import java.nio.file.*;
import java.util.*;

/** Replay tests/fixtures_sturm/sturm.tsv (read in place) through the real root count and isolation methods. */
public final class SturmTest {
    private SturmTest() {}
    private static void require(boolean ok, String message) { if (!ok) throw new AssertionError(message); }
    private static long[] longs(String s) { return Arrays.stream(s.split(",")).mapToLong(Long::parseLong).toArray(); }

    /** Run the checks.
     * @param args unused
     * @throws Exception on an unreadable fixture
     */
    public static void main(String[] args) throws Exception {
        int exact = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures_sturm/sturm.tsv"))) {
            if (line.startsWith("#") || line.startsWith("id\t")) continue;
            String[] f = line.split("\t", -1);
            long[] c = longs(f[2]);
            int count = Integer.parseInt(f[3]);
            try {
                require(Roots.countRealRoots(c) == count, f[0] + " count");
                exact++;
            } catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.OVERFLOW, f[0] + " " + e.kind); }
            for (String part : f[5].split(";")) {
                String[] sp = part.split(":");
                String[] ends = sp[0].split(",");
                String[] a = ends[0].split("/"), b = ends[1].split("/");
                try {
                    require(Roots.countRealRootsIn(c, Long.parseLong(a[0]), Long.parseLong(a[1]),
                            Long.parseLong(b[0]), Long.parseLong(b[1])) == Integer.parseInt(sp[1]), f[0] + " in");
                } catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.OVERFLOW, f[0] + " in " + e.kind); }
            }
            String[] want = f[4].isEmpty() ? new String[0] : f[4].split(";");
            try {
                Roots.RefinedRoot[] got = Roots.realRoots(c);
                require(got.length == want.length, f[0] + " root count");
                for (int i = 0; i < got.length; i++) {
                    double w = Double.parseDouble(want[i]);
                    require(Math.abs(got[i].root() - w) <= 1e-6 * Math.max(Math.abs(w), 1.0), f[0] + " root");
                }
            } catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.OVERFLOW, f[0] + " roots " + e.kind); }
        }
        require(exact >= 80, "exact rows " + exact);
        long[] cubic = {1, -3, 0, 1};
        require(Roots.countRealRoots(cubic) == 3, "cubic");
        require(Roots.countPositiveRoots(cubic) == 2 && Roots.countNegativeRoots(cubic) == 1, "signs");
        require(Roots.signChanges(cubic) == 2, "sign changes");
        require(Roots.hasMultipleRoot(new long[] {2, -3, 0, 1}), "multiple");
        require(Roots.rootBound(cubic) == 4.0, "bound");
        require(Roots.countRealRootsRational(new long[] {-1, 0, 1}, new long[] {4, 1, 1}) == 2, "rational");
        require(Roots.countRealRootsInRational(new long[] {-1, 0, 1}, new long[] {4, 1, 1}, 0, 1, 1, 1) == 1, "rational in");
        Roots.Interval[] ivs = Roots.isolateRealRoots(cubic);
        require(ivs.length == 3, "isolate");
        require(Math.abs(Roots.refineRealRoots(cubic, ivs, 1e-12)[0].root() + 1.879385241571817) < 1e-9, "refine");
        try {
            Roots.countRealRoots(new long[33]);
            throw new AssertionError("degree 32 accepted");
        } catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.INVALID_INPUT, "kind " + e.kind); }
        try {
            Roots.isolateRealRoots(new long[0]);
            throw new AssertionError("empty accepted");
        } catch (Roots.RootsException e) { require(e.kind == Roots.ErrorKind.INVALID_INPUT, "empty kind " + e.kind); }
        System.out.println("Java real root count and isolation: ok");
    }
}
