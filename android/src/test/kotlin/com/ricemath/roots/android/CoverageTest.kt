package com.ricemath.roots.android

import java.nio.file.Files
import java.nio.file.Path

internal fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private val main = "android/src/main/kotlin/com/ricemath/roots/android"

private fun kotlinName(symbol: String): String {
    val parts = symbol.removePrefix("rm_roots_").split("_")
    return parts.mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }.joinToString("")
}

/** Calls every function of the package once, in both precisions and both detail forms. */
private fun callAll() {
    val f = { x: Double -> x * x - 2.0 }
    val s = { x: Double -> Slopes(x * x - 2.0, 2.0 * x, 2.0) }
    val g = { x: Float -> x * x - 2.0f }
    val t = { x: Float -> SlopesF32(x * x - 2.0f, 2.0f * x, 2.0f) }
    for (d in listOf(false, true)) {
        check(bisect(0.0, 2.0, detail = d, f = f).root in 1.41..1.42, "bisect")
        check(brent(0.0, 2.0, detail = d, f = f).root in 1.41..1.42, "brent")
        check(toms748(0.0, 2.0, detail = d, f = f).root in 1.41..1.42, "toms748")
        check(chandrupatla(0.0, 2.0, detail = d, f = f).root in 1.41..1.42, "chandrupatla")
        check(itp(0.0, 2.0, detail = d, f = f).root in 1.41..1.42, "itp")
        check(ridders(0.0, 2.0, detail = d, f = f).root in 1.41..1.42, "ridders")
        check(newton(0.0, 2.0, 1.0, detail = d, f = s).root in 1.41..1.42, "newton")
        check(halley(0.0, 2.0, 1.0, detail = d, f = s).root in 1.41..1.42, "halley")
        check(expandBracket(1.0, 1.2, detail = d, f = f).hi > 1.4, "expandBracket")
        check(bisectF32(0.0f, 2.0f, detail = d, f = g).root in 1.41f..1.42f, "bisectF32")
        check(brentF32(0.0f, 2.0f, detail = d, f = g).root in 1.41f..1.42f, "brentF32")
        check(toms748F32(0.0f, 2.0f, detail = d, f = g).root in 1.41f..1.42f, "toms748F32")
        check(chandrupatlaF32(0.0f, 2.0f, detail = d, f = g).root in 1.41f..1.42f, "chandrupatlaF32")
        check(itpF32(0.0f, 2.0f, detail = d, f = g).root in 1.41f..1.42f, "itpF32")
        check(riddersF32(0.0f, 2.0f, detail = d, f = g).root in 1.41f..1.42f, "riddersF32")
        check(newtonF32(0.0f, 2.0f, 1.0f, detail = d, f = t).root in 1.41f..1.42f, "newtonF32")
        check(halleyF32(0.0f, 2.0f, 1.0f, detail = d, f = t).root in 1.41f..1.42f, "halleyF32")
        check(expandBracketF32(1.0f, 1.2f, detail = d, f = g).hi > 1.4f, "expandBracketF32")
    }
    check(optionsDefault().maxIter > 0 && optionsDefaultF32().maxIter > 0, "options")
    check(version().isNotEmpty() && statusName(ErrorKind.PANIC).isNotEmpty(), "names")
    check(systemWorkLen(2) == 30L && systemWorkLen(0) == 0L, "work length")
    check(systemOptionsDefault().maxEvals > 0 && systemOptionsDefaultF32().maxEvals > 0, "system options")
}

/** Each C function of the header has a native entry point and a call in the package, or a line in docs/language-coverage.md. */
fun runCoverage() {
    callAll()
    val headerPath = System.getenv("RICEMATH_ROOTS_HEADER") ?: "capi/include/ricemath_roots.h"
    val header = Files.readString(Path.of(headerPath))
    val table = Files.readString(Path.of("docs/language-coverage.md"))
    val native = Files.readString(Path.of("$main/Native.kt"))
    val calls = listOf("Roots.kt", "Systems.kt").joinToString("\n") { Files.readString(Path.of("$main/$it")) }
    val tabled = Regex("(?m)^\\|\\s*Android\\s*\\|\\s*`?(rm_roots_\\w+)`?\\s*\\|\\s*(\\S.*)\\|\\s*$")
        .findAll(table).associate { it.groupValues[1] to it.groupValues[2].trim() }
    val symbols = Regex("(?m)^(?:u?int32_t|size_t|const char \\*)\\s*(rm_roots_\\w+)\\s*\\(").findAll(header).map { it.groupValues[1] }.toList()
    check(symbols.size > 60, "no declarations read")
    var covered = 0
    for (symbol in symbols) {
        val name = kotlinName(symbol)
        if (symbol in tabled) {
            check(tabled.getValue(symbol).length > 10, "empty reason for $symbol")
            check(!native.contains("fun $name("), "$symbol has a call and a line in the table")
            continue
        }
        check(native.contains("external fun $name("), "no JNI function for $symbol")
        check(calls.contains("Native.$name("), "no call of Native.$name for $symbol")
        covered++
    }
    check(covered > 40, "too few functions covered")
    println("Android header coverage: $covered functions have a JNI call, ${tabled.size} have a reason in the table")
}
