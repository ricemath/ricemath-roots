package com.ricemath.roots.kotlin

import java.io.File
import java.nio.file.Files
import java.nio.file.Path
import java.util.concurrent.TimeUnit

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

/** Compiles and runs the Kotlin examples of the page; each printed output must equal the page. */
fun runDocumentation() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    val blocks = Regex("```kotlin\\n(.*?)```.*?Output:.*?```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).findAll(page).toList()
    require(blocks.size == 3, "expected a complete example, an error example and a systems example")
    val classes = System.getProperty("java.class.path")
    val folder = Path.of("target/kotlin/examples")
    Files.createDirectories(folder)
    val kotlinc = System.getProperty("kotlinc", "kotlinc")
    val compiles = blocks.mapIndexed { i, m ->
        val dir = folder.resolve("e$i")
        Files.createDirectories(dir)
        Files.writeString(dir.resolve("Example.kt"), m.groupValues[1])
        ProcessBuilder(
            kotlinc, "-Werror", "-jvm-target", "22", "-cp", classes, "-d", dir.resolve("out").toString(),
            dir.resolve("Example.kt").toString(),
        ).inheritIO().start()
    }
    for (p in compiles) require(p.waitFor(50, TimeUnit.SECONDS) && p.exitValue() == 0, "example compilation")
    val java = Path.of(System.getProperty("java.home"), "bin", "java").toString()
    for ((i, m) in blocks.withIndex()) {
        val out = folder.resolve("e$i").resolve("out")
        val child = ProcessBuilder(
            java, "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.roots.lib=" + System.getProperty("ricemath.roots.lib"),
            "-cp", classes + File.pathSeparator + out, "ExampleKt",
        ).start()
        require(child.waitFor(10, TimeUnit.SECONDS), "example timeout")
        val output = String(child.inputStream.readAllBytes()).replace("\r\n", "\n")
        val error = String(child.errorStream.readAllBytes())
        require(child.exitValue() == 0 && output == m.groupValues[2] && error.isBlank(), "example $i printed: $output$error")
    }
    println("Kotlin user page: the three examples compile and print the documented output")
}
