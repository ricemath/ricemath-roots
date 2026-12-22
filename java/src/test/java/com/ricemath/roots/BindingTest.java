package com.ricemath.roots;

/** Plain Java binding checks; run from the repository root. */
public final class BindingTest {
    private BindingTest() {}
    /** Run the checks. @param args unused */
    public static void main(String[] args) throws Exception {
        var result = Roots.brent(x -> x * x - 2, 0.0, 2.0, Roots.optionsDefault());
        if (Math.abs(result.root() - Math.sqrt(2)) > 2e-12) {
            throw new AssertionError(result);
        }
        System.out.println("Java binding: OK");
    }
}
