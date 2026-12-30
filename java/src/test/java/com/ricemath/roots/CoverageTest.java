package com.ricemath.roots;

import java.nio.file.*;
import java.util.*;
import java.util.regex.*;

/** Header and user-page coverage checks. */
public final class CoverageTest {
    private CoverageTest() {}
    /** Check every C declaration and the documented examples.
     * @param args unused
     * @throws Exception on an unreadable input
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_roots.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Matcher declarations = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_roots_\\w+)\\s*\\(").matcher(header);
        int count = 0;
        while (declarations.find()) {
            String symbol = declarations.group(1);
            String c = symbol.substring("rm_roots_".length());
            boolean single = c.endsWith("_f32");
            if (single) c = c.substring(0, c.length() - 4);
            StringBuilder name = new StringBuilder();
            for (String part : c.split("_")) {
                name.append(name.isEmpty() ? part : Character.toUpperCase(part.charAt(0)) + part.substring(1));
            }
            if (single && c.equals("options_default")) name.append("F32");
            final String javaName = name.toString();
            boolean found = Arrays.stream(Roots.class.getDeclaredMethods()).anyMatch(m -> {
                if (!java.lang.reflect.Modifier.isPublic(m.getModifiers()) || !m.getName().equals(javaName)) return false;
                return cIsOptions(javaName) || !single || Arrays.asList(m.getParameterTypes()).contains(float.class)
                    || Arrays.asList(m.getParameterTypes()).contains(float[].class);
            });
            if (!found && !page.contains("Excluded: `" + symbol + "` — ")) {
                throw new AssertionError("No Java method or documented exclusion for " + symbol);
            }
            count++;
        }
        if (count == 0) throw new AssertionError("No declarations read");
        for (String token : List.of("root = 1.4142135624", "NO_SIGN_CHANGE", "## Release notes",
                "<!-- user-page -->", "https://github.com/ricemath/ricemath-roots/tree/main/java")) {
            if (!page.contains(token)) throw new AssertionError("Missing user-page content: " + token);
        }
        for (String name : List.of("bisect", "brent", "toms748", "chandrupatla", "itp", "ridders",
                "newton", "halley", "expandBracket", "quadratic", "cubic", "polynomial", "polynomialErrors", "optionsDefault", "version", "statusName")) {
            if (!page.contains("### " + name)) throw new AssertionError("Missing function " + name);
        }
        System.out.println("Java header and user page: " + count + " functions covered");
    }
    private static boolean cIsOptions(String name) { return name.startsWith("optionsDefault") || name.startsWith("systemOptionsDefault"); }
}
