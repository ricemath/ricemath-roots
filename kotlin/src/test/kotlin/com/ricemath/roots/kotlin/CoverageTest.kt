package com.ricemath.roots.kotlin

import java.nio.file.Files
import java.nio.file.Path

private val called = HashSet<String>()

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

/** Names the Kotlin function that is called, so the test can compare the set with the C header. */
private fun <T> call(name: String, detail: Boolean, block: (Boolean) -> T): T {
    val r = block(detail)
    called.add(if (detail) "${name}Detail" else name)
    return r
}

/** Kotlin name of a C function: `rm_roots_expand_bracket_detail_f32` gives `expandBracketDetailF32`. */
private fun kotlinName(symbol: String): String {
    val parts = symbol.removePrefix("rm_roots_").split("_")
    return parts.mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }.joinToString("")
}

/** Every function of the C header is called here, in both detail forms and both precisions. */
fun runCoverage() {
    val f = { x: Double -> x * x - 2.0 }
    val s = { x: Double -> Slopes(x * x - 2.0, 2.0 * x, 2.0) }
    val g = { x: Float -> x * x - 2.0f }
    val t = { x: Float -> SlopesF32(x * x - 2.0f, 2.0f * x, 2.0f) }
    for (d in listOf(false, true)) {
        call("bisect", d) { bisect(0.0, 2.0, detail = it, f = f) }
        call("brent", d) { brent(0.0, 2.0, detail = it, f = f) }
        call("toms748", d) { toms748(0.0, 2.0, detail = it, f = f) }
        call("chandrupatla", d) { chandrupatla(0.0, 2.0, detail = it, f = f) }
        call("itp", d) { itp(0.0, 2.0, detail = it, f = f) }
        call("ridders", d) { ridders(0.0, 2.0, detail = it, f = f) }
        call("newton", d) { newton(0.0, 2.0, 1.0, detail = it, f = s) }
        call("halley", d) { halley(0.0, 2.0, 1.0, detail = it, f = s) }
        call("expandBracket", d) { expandBracket(1.0, 1.2, detail = it, f = f) }
        call("bisectF32", d) { bisectF32(0.0f, 2.0f, detail = it, f = g) }
        call("brentF32", d) { brentF32(0.0f, 2.0f, detail = it, f = g) }
        call("toms748F32", d) { toms748F32(0.0f, 2.0f, detail = it, f = g) }
        call("chandrupatlaF32", d) { chandrupatlaF32(0.0f, 2.0f, detail = it, f = g) }
        call("itpF32", d) { itpF32(0.0f, 2.0f, detail = it, f = g) }
        call("riddersF32", d) { riddersF32(0.0f, 2.0f, detail = it, f = g) }
        call("newtonF32", d) { newtonF32(0.0f, 2.0f, 1.0f, detail = it, f = t) }
        call("halleyF32", d) { halleyF32(0.0f, 2.0f, 1.0f, detail = it, f = t) }
        call("expandBracketF32", d) { expandBracketF32(1.0f, 1.2f, detail = it, f = g) }
    }
    call("systemWorkLen", false) { systemWorkLen(2) }
    call("systemOptionsDefault", false) { systemOptionsDefault() }
    call("systemOptionsDefaultF32", false) { systemOptionsDefaultF32() }
    val sf = { x: DoubleArray, o: DoubleArray -> o[0] = x[0] - 1.0; true }
    val sj = { _: DoubleArray, o: DoubleArray -> o[0] = 1.0; true }
    val sf32 = { x: FloatArray, o: FloatArray -> o[0] = x[0] - 1.0f; true }
    val sj32 = { _: FloatArray, o: FloatArray -> o[0] = 1.0f; true }
    call("solveSystem", false) { solveSystem(doubleArrayOf(3.0), f = sf) }
    call("solveSystemWithJacobian", false) { solveSystemWithJacobian(doubleArrayOf(3.0), jac = sj, f = sf) }
    call("solveSystemF32", false) { solveSystemF32(floatArrayOf(3.0f), f = sf32) }
    call("solveSystemWithJacobianF32", false) { solveSystemWithJacobianF32(floatArrayOf(3.0f), jac = sj32, f = sf32) }
    call("optionsDefault", false) { optionsDefault() }
    call("optionsDefaultF32", false) { optionsDefaultF32() }
    call("version", false) { version() }
    call("statusName", false) { statusName(com.ricemath.roots.Roots.ErrorKind.PANIC) }

    // Normalise: `bisectF32` with detail is `bisectDetailF32` in the header naming.
    val seen = called.map { it.replace(Regex("^(\\w+?)(F32)?(Detail)?$")) { m ->
        m.groupValues[1] + m.groupValues[3] + m.groupValues[2]
    } }.toSet()
    val headerPath = System.getenv("RICEMATH_ROOTS_HEADER") ?: "capi/include/ricemath_roots.h"
    val tablePath = System.getenv("RICEMATH_ROOTS_COVERAGE_TABLE") ?: "docs/language-coverage.md"
    val header = Files.readString(Path.of(headerPath))
    val table = Files.readString(Path.of(tablePath))
    val tabled = Regex("(?m)^\\|\\s*Kotlin\\s*\\|\\s*`?(rm_roots_\\w+)`?\\s*\\|").findAll(table).map { it.groupValues[1] }.toSet()
    val symbols = Regex("(?:u?int32_t|const char \\*)\\s*(rm_roots_\\w+)\\s*\\(").findAll(header).map { it.groupValues[1] }.toList()
    require(symbols.isNotEmpty(), "no declarations read")
    val source = listOf("Roots.kt", "Systems.kt").joinToString("\n") {
        Files.readString(Path.of("kotlin/src/main/kotlin/com/ricemath/roots/kotlin/$it"))
    }
    val page = Files.readString(Path.of("kotlin/README.md"))
    for (symbol in symbols) {
        val name = kotlinName(symbol)
        val excluded = symbol in tabled
        require(excluded || name in seen, "no Kotlin call and no line in docs/language-coverage.md for $symbol")
        val base = name.replace("Detail", "")
        require(excluded || source.contains("fun $base(") || source.contains("fun ${base.removeSuffix("F32")}F32("), "no Kotlin function for $symbol")
    }
    for (token in listOf(
        "Output:", "## Release notes", "<!-- user-page -->", "https://github.com/ricemath/ricemath-roots/tree/main/kotlin",
        "Java 22", "Android",
    )) require(page.contains(token), "missing page text: $token")
    for (name in listOf(
        "bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley", "expandBracket",
        "optionsDefault", "version", "statusName", "systemWorkLen", "systemOptionsDefault", "solveSystem", "solveSystemWithJacobian",
    )) require(page.contains("### $name"), "missing function section $name")
    println("Kotlin header and user page: ${symbols.size} functions covered")
}
