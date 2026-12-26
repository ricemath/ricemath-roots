package com.ricemath.roots.android

import java.nio.file.Files
import java.nio.file.Path
import java.util.stream.Collectors

internal fun failure(block: () -> Unit): RootsError {
    try {
        block()
    } catch (e: RootsError) {
        return e
    }
    throw AssertionError("no error")
}

/** Each rejected input gives the error class of its kind with its fields, and the process goes on. */
fun runErrors() {
    val noSign = failure { brent(-1.0, 1.0) { x -> x * x + 1 } }
    check(noSign is RootsError.NoSignChange && noSign.kind == ErrorKind.NO_SIGN_CHANGE, "no sign change")
    check(noSign.message!!.contains("NO_SIGN_CHANGE"), "no sign change text")
    val noSignDetail = failure { brent(-1.0, 1.0, detail = true) { x -> x * x + 1 } }
    check(noSignDetail.lo == -1.0 && noSignDetail.hi == 1.0 && noSignDetail.fLo == 2.0 && noSignDetail.fHi == 2.0, "fields")
    val bad = failure { bisect(0.0, Double.NaN, detail = true) { x -> x } }
    check(bad is RootsError.InvalidInput && bad.reason.isNotEmpty(), "invalid input")
    val negative = failure { brent(0.0, 2.0, SolveOptions(-1.0, 0.0, 10)) { x -> x - 1 } }
    check(negative is RootsError.InvalidInput, "invalid option")
    val limit = failure { bisect(0.0, 2.0, SolveOptions(0.0, 0.0, 1)) { x -> x * x - 2 } }
    check(limit is RootsError.IterationLimit && limit.lo < limit.hi && limit.x.isFinite(), "iteration limit")
    val nan = failure { brent(0.0, 2.0) { Double.NaN } }
    check(nan is RootsError.NonFiniteValue, "non finite")
    val single = failure { brentF32(-1.0f, 1.0f, detail = true) { x -> x * x + 1.0f } }
    check(single is RootsError.NoSignChange && single.lo == -1.0 && single.hi == 1.0, "float error")
    check(failure { expandBracket(1.0, 2.0, factor = 0.5) { x -> x } } is RootsError.InvalidInput, "bad factor")
    val names = listOf(noSign, bad, limit, nan).map {
        when (it) {
            is RootsError.NoSignChange -> "no-sign-change"
            is RootsError.NonFiniteValue -> "non-finite"
            is RootsError.InvalidInput -> "invalid"
            is RootsError.IterationLimit -> "limit"
            is RootsError.NullPointer -> "null"
            is RootsError.Panic -> "panic"
            is RootsError.UnknownError -> "unknown"
        }
    }
    check(names == listOf("no-sign-change", "invalid", "limit", "non-finite"), "exhaustive when")
    check(brent(0.0, 2.0) { x -> x * x - 2 }.root > 1.41, "process continues")
    println("Android errors: 7 kinds checked; the process went on")
}

/** Systems: roots, the Jacobian forms, a refused point, bad sizes. */
fun runSystems() {
    val f = { x: DoubleArray, o: DoubleArray -> o[0] = x[0] * x[0] + x[1] * x[1] - 4.0; o[1] = x[0] - x[1]; true }
    val j = { x: DoubleArray, o: DoubleArray -> o[0] = 2 * x[0]; o[1] = 2 * x[1]; o[2] = 1.0; o[3] = -1.0; true }
    val a = solveSystem(doubleArrayOf(1.0, 1.5), f = f)
    val b = solveSystemWithJacobian(doubleArrayOf(1.0, 1.5), jac = j, f = f)
    check(Math.abs(a.x[0] - Math.sqrt(2.0)) < 1e-6 && Math.abs(b.x[1] - Math.sqrt(2.0)) < 1e-6, "roots")
    check(a.f.size == 2 && b.jacobianEvaluations > 0 && a.stop == SystemStopReason.RESIDUAL, "counters")
    val c = solveSystemF32(floatArrayOf(1.0f, 1.5f)) { x, o -> o[0] = x[0] * x[0] + x[1] * x[1] - 4.0f; o[1] = x[0] - x[1]; true }
    check(Math.abs(c.x[0] - 1.4142135f) < 1e-3f, "f32 root")
    val refused = failure { solveSystem(doubleArrayOf(1.0, 1.5)) { _, _ -> false } }
    check(refused is RootsError.InvalidInput, "refused point")
    check(failure { solveSystem(DoubleArray(0), f = f) } is RootsError.InvalidInput, "no unknowns")
    check(failure { solveSystem(DoubleArray(51)) { _, _ -> true } } is RootsError.InvalidInput, "too many unknowns")
    val scaled = solveSystem(doubleArrayOf(1.0, 1.5), SystemOptions(1e-10, 1e-10, 1000, doubleArrayOf(1.0, 1.0), doubleArrayOf(1e-6, 1e-6)), f)
    check(scaled.residual < 1e-6, "scale and step")
    println("Android systems: roots, Jacobian, refusal and sizes checked")
}

private class Boom(message: String) : RuntimeException(message)

private fun sameException(name: String, block: (Boom) -> Any?) {
    val boom = Boom(name)
    try {
        if (block(boom) === boom) throw AssertionError("$name: returned the exception")
    } catch (e: Boom) {
        check(e === boom, "$name: another exception")
        return
    }
    throw AssertionError("$name: no exception")
}

/** A callback that throws stops the solve; the same exception reaches the caller; later calls work. */
fun runCallbacks() {
    for (d in listOf(false, true)) {
        sameException("bisect") { e -> bisect(0.0, 2.0, detail = d) { _ -> throw e } }
        sameException("brent late") { e ->
            var n = 0
            brent(0.0, 2.0, detail = d) { x -> if (++n > 3) throw e else x * x - 2 }
        }
        sameException("toms748") { e -> toms748(0.0, 2.0, detail = d) { _ -> throw e } }
        sameException("newton") { e -> newton(0.0, 2.0, 1.0, detail = d) { _ -> throw e } }
        sameException("halley") { e -> halley(0.0, 2.0, 1.0, detail = d) { _ -> throw e } }
        sameException("expand") { e -> expandBracket(1.0, 2.0, detail = d) { _ -> throw e } }
        sameException("bisect f32") { e -> bisectF32(0.0f, 2.0f, detail = d) { _ -> throw e } }
        sameException("newton f32") { e -> newtonF32(0.0f, 2.0f, 1.0f, detail = d) { _ -> throw e } }
        sameException("halley f32") { e -> halleyF32(0.0f, 2.0f, 1.0f, detail = d) { _ -> throw e } }
    }
    var calls = 0
    sameException("stops") { e -> bisect(0.0, 2.0) { x -> calls++; if (calls == 5) throw e else x - 1.0 } }
    check(calls == 5, "the solve went on after the exception: $calls calls")
    sameException("system") { e -> solveSystem(doubleArrayOf(1.0)) { _, _ -> throw e } }
    sameException("jacobian") { e ->
        solveSystemWithJacobian(doubleArrayOf(1.0), jac = { _, _ -> throw e }, f = { x, o -> o[0] = x[0] - 3.0; true })
    }
    sameException("system f32") { e -> solveSystemF32(floatArrayOf(1.0f)) { _, _ -> throw e } }
    sameException("jacobian f32") { e ->
        solveSystemWithJacobianF32(floatArrayOf(1.0f), jac = { _, _ -> throw e }, f = { x, o -> o[0] = x[0] - 3.0f; true })
    }
    // An Error (not an Exception) passes through as well.
    try {
        brent(0.0, 2.0) { _ -> throw StackOverflowError() }
        throw AssertionError("no error")
    } catch (e: StackOverflowError) {
        // expected
    }
    check(brent(0.0, 2.0) { x -> x * x - 2 }.root > 1.41, "the process went on")
    println("Android callbacks: exceptions reach the caller unchanged")
}

/** Four threads solve at once; each result is the same as the result of one thread. */
fun runThreads() {
    val expected = DoubleArray(4) { k -> brent(0.0, 4.0) { x -> x * x - (k + 2.0) }.root }
    val failures = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val threads = (0 until 4).map { k ->
        Thread {
            repeat(2000) {
                val r = brent(0.0, 4.0) { x -> x * x - (k + 2.0) }.root
                if (r.toRawBits() != expected[k].toRawBits()) failures.add("thread $k")
                val s = solveSystem(doubleArrayOf(1.0 + k)) { x, o -> o[0] = x[0] - 3.0; true }
                if (Math.abs(s.x[0] - 3.0) > 1e-6) failures.add("system $k")
            }
        }
    }
    threads.forEach { it.start() }
    threads.forEach { it.join() }
    check(failures.isEmpty(), "threads: ${failures.stream().limit(3).collect(Collectors.toList())}")
    println("Android threads: 4 threads, 8000 solves agree")
}

/** The Kotlin files use no class that Android does not have. */
fun runSources() {
    val banned = listOf("java.lang.foreign", "java.lang.reflect", "kotlin.reflect", "java.io", "java.nio", "::class", "Class.forName")
    val files = Files.walk(Path.of("android/src/main/kotlin")).filter { it.toString().endsWith(".kt") }.collect(Collectors.toList())
    check(files.size >= 4, "no Kotlin files found")
    for (file in files) {
        val text = Files.readString(file)
        for (word in banned) check(!text.contains(word), "$file uses $word")
        check(!text.contains("System.load(") && !text.contains("File("), "$file reads a file")
    }
    check(Files.readString(Path.of("android/src/main/kotlin/com/ricemath/roots/android/Native.kt")).contains("System.loadLibrary("), "loadLibrary")
    println("Android sources: ${files.size} files, no foreign, reflection or file access")
}
