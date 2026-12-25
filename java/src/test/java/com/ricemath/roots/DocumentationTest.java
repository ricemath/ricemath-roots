package com.ricemath.roots;

import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.regex.*;
import javax.tools.ToolProvider;

/** Compile and execute the actual Java snippets in the user page. */
public final class DocumentationTest {
    private DocumentationTest() {}
    /** Check each Java block and its printed output.
     * @param args unused
     * @throws Exception if compilation or execution fails
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        Matcher blocks = Pattern.compile("```java\\n(.*?)```.*?Output:.*?```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        Path folder = Path.of("target/java/examples"); Files.createDirectories(folder);
        int count = 0;
        while (blocks.find()) {
            String code = blocks.group(1), expected = blocks.group(2);
            String name = count == 0 ? "Example" : count == 1 ? "ErrorExample" : count == 2 ? "PolynomialExample" : "SystemExample";
            if (count == 1 || count == 2) code = "import com.ricemath.roots.Roots;\npublic class " + name
                    + " { public static void main(String[] args) {\n" + code + "\n}}\n";
            Path source = folder.resolve(name + ".java"); Files.writeString(source, code);
            int status = ToolProvider.getSystemJavaCompiler().run(null, null, null, "--release", "22",
                    "-Xlint:all", "-Werror", "-cp", System.getProperty("java.class.path"),
                    "-d", folder.toString(), source.toString());
            if (status != 0) throw new AssertionError("documentation compilation");
            var command = List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                    "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED", "-Dricemath.roots.lib=" + System.getProperty("ricemath.roots.lib"),
                    "-cp", System.getProperty("java.class.path") + java.io.File.pathSeparator + folder, name);
            Process child = new ProcessBuilder(command).start();
            if (!child.waitFor(5, TimeUnit.SECONDS)) { child.destroyForcibly(); throw new AssertionError("example timeout"); }
            String output = new String(child.getInputStream().readAllBytes(), StandardCharsets.UTF_8).replace("\r\n", "\n");
            String error = new String(child.getErrorStream().readAllBytes(), StandardCharsets.UTF_8);
            if (child.exitValue() != 0 || !output.equals(expected) || !error.isBlank()) throw new AssertionError(output + error);
            count++;
        }
        if (count != 4) throw new AssertionError("expected complete solve, error, polynomial and system examples");
        System.out.println("Java user page: all four examples compile and print the documented output");
    }
}
