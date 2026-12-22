package com.ricemath.roots;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.jar.*;

/** Exercise loader branches in fresh Java processes. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String currentPlatform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        return (os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux") + "-"
                + (arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64");
    }
    private static void probe(List<String> extra, String environment, String classpath, boolean success) throws Exception {
        probe(extra, environment, classpath, success, null);
    }
    private static void probe(List<String> extra, String environment, String classpath, boolean success, String platform) throws Exception {
        List<String> command = new ArrayList<>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED"));
        command.addAll(extra);
        command.addAll(List.of("-cp", classpath, LoaderTest.class.getName(), "probe"));
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ROOTS_LIB");
        if (environment != null) builder.environment().put("RICEMATH_ROOTS_LIB", environment);
        Process child = builder.start();
        if (!child.waitFor(8, TimeUnit.SECONDS)) { child.destroyForcibly(); throw new AssertionError("loader timeout"); }
        String output = new String(child.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (success) {
            if (child.exitValue() != 0 || !output.contains("loaded")) throw new AssertionError(command + "\n" + output);
        } else if (child.exitValue() == 0 || !output.contains("ricemath.roots.lib")
                || !output.contains(System.mapLibraryName("ricemath_roots_capi"))
                || (platform != null && !output.contains(platform))) {
            throw new AssertionError("missing actionable loader error: " + output);
        }
    }
    /** Run the loader checks or the isolated child probe.
     * @param args probe for a child, otherwise ignored
     * @throws Exception if a child or file operation fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("probe")) {
            if (Roots.version().isBlank()) throw new AssertionError("version");
            System.out.println("loaded"); return;
        }
        String library = Path.of(System.getProperty("ricemath.roots.lib")).toAbsolutePath().toString();
        String cp = System.getProperty("java.class.path");
        String missing = Path.of("target/java/absent-library").toAbsolutePath().toString();
        probe(List.of("-Dricemath.roots.lib=" + library), missing, cp, true);
        probe(List.of("-Dricemath.roots.lib=" + missing), library, cp, true);
        probe(List.of(), library, cp, true);
        probe(List.of("-Djava.library.path=" + Path.of(library).getParent()), null, cp, true);
        probe(List.of("-Djava.library.path=" + missing, "-Dricemath.roots.lib=" + missing), null, cp, false);
        // A local jar verifies the same resource path used by native packaging.
        String platform = System.getProperty("ricemath.roots.platform", currentPlatform());
        Path jar = Path.of("target/java/loader-test.jar");
        try (var output = new JarOutputStream(Files.newOutputStream(jar));
                var files = Files.walk(Path.of("target/java/classes"))) {
            for (Path file : files.filter(Files::isRegularFile).sorted().toList()) {
                output.putNextEntry(new JarEntry(Path.of("target/java/classes").relativize(file).toString().replace(File.separatorChar, '/')));
                Files.copy(file, output); output.closeEntry();
            }
            output.putNextEntry(new JarEntry("native/" + platform + "/" + System.mapLibraryName("ricemath_roots_capi")));
            Files.copy(Path.of(library), output); output.closeEntry();
        }
        probe(List.of("-Djava.library.path=" + missing), null, jar.toString(), true);
        // A platform the jar does not hold: the error names the platform and the property.
        probe(List.of("-Dricemath.roots.platform=plan9-riscv", "-Djava.library.path=" + missing), null, jar.toString(), false, "plan9-riscv");
        System.out.println("Java loader: property, environment, jar, system path and failure OK");
    }
}
