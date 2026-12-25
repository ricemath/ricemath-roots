package com.ricemath.roots

import com.ricemath.roots.kotlin.RootResult
import com.ricemath.roots.kotlin.RootResultF32
import com.ricemath.roots.kotlin.RootsError
import com.ricemath.roots.kotlin.Slopes
import com.ricemath.roots.kotlin.SlopesF32
import com.ricemath.roots.kotlin.StopReason
import com.ricemath.roots.kotlin.bisect
import com.ricemath.roots.kotlin.bisectF32
import com.ricemath.roots.kotlin.brent
import com.ricemath.roots.kotlin.brentF32
import com.ricemath.roots.kotlin.chandrupatla
import com.ricemath.roots.kotlin.chandrupatlaF32
import com.ricemath.roots.kotlin.expandBracket
import com.ricemath.roots.kotlin.expandBracketF32
import com.ricemath.roots.kotlin.halley
import com.ricemath.roots.kotlin.halleyF32
import com.ricemath.roots.kotlin.itp
import com.ricemath.roots.kotlin.itpF32
import com.ricemath.roots.kotlin.newton
import com.ricemath.roots.kotlin.newtonF32
import com.ricemath.roots.kotlin.optionsDefault
import com.ricemath.roots.kotlin.optionsDefaultF32
import com.ricemath.roots.kotlin.ridders
import com.ricemath.roots.kotlin.riddersF32
import com.ricemath.roots.kotlin.toms748
import com.ricemath.roots.kotlin.toms748F32
import java.lang.foreign.Arena
import java.lang.foreign.FunctionDescriptor
import java.lang.foreign.ValueLayout
import java.nio.file.Files
import java.nio.file.Path
import java.util.Locale
import kotlin.math.abs
import kotlin.math.nextUp
import kotlin.math.ulp

// This file is in the package of the Java binding because the catalog callback of the C library is
// reached through the package-private handle of the Java class. All solving goes through the Kotlin package.

private val catalog = Roots.nativeFunction(
    "catalog_fd2",
    FunctionDescriptor.ofVoid(
        ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
    ),
)

private val methods = listOf("bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley")

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun evaluate(index: Int, x: Double): Slopes =
    Arena.ofConfined().use { arena ->
        val context = arena.allocateFrom(ValueLayout.JAVA_INT, index)
        val v = arena.allocate(8, 8)
        val d = arena.allocate(8, 8)
        val dd = arena.allocate(8, 8)
        catalog.invokeWithArguments(x, context, v, d, dd)
        Slopes(
            v.get(ValueLayout.JAVA_DOUBLE, 0), d.get(ValueLayout.JAVA_DOUBLE, 0), dd.get(ValueLayout.JAVA_DOUBLE, 0),
        )
    }

/** One result in a form that does not depend on the precision. */
private class Found(val x: Double, val v: Double, val lo: Double, val hi: Double, val iterations: Long, val evaluations: Long, val stop: StopReason)

private fun found(r: RootResult) = Found(r.root, r.value, r.lo, r.hi, r.iterations, r.evaluations, r.stop)
private fun found(r: RootResultF32) =
    Found(r.root.toDouble(), r.value.toDouble(), r.lo.toDouble(), r.hi.toDouble(), r.iterations, r.evaluations, r.stop)

private fun solve(method: String, index: Int, a: Double, b: Double, x0: Double): Found {
    val f = { x: Double -> evaluate(index, x).value }
    val s = { x: Double -> evaluate(index, x) }
    return found(
        when (method) {
            "bisect" -> bisect(a, b, f = f)
            "brent" -> brent(a, b, f = f)
            "toms748" -> toms748(a, b, f = f)
            "chandrupatla" -> chandrupatla(a, b, f = f)
            "itp" -> itp(a, b, f = f)
            "ridders" -> ridders(a, b, f = f)
            "newton" -> newton(a, b, x0, f = s)
            else -> halley(a, b, x0, f = s)
        },
    )
}

private fun solveF32(method: String, index: Int, a: Double, b: Double, x0: Double): Found {
    val f = { x: Float -> evaluate(index, x.toDouble()).value.toFloat() }
    val s = { x: Float ->
        evaluate(index, x.toDouble()).let { SlopesF32(it.value.toFloat(), it.d1.toFloat(), it.d2.toFloat()) }
    }
    val (fa, fb, f0) = Triple(a.toFloat(), b.toFloat(), x0.toFloat())
    return found(
        when (method) {
            "bisect" -> bisectF32(fa, fb, f = f)
            "brent" -> brentF32(fa, fb, f = f)
            "toms748" -> toms748F32(fa, fb, f = f)
            "chandrupatla" -> chandrupatlaF32(fa, fb, f = f)
            "itp" -> itpF32(fa, fb, f = f)
            "ridders" -> riddersF32(fa, fb, f = f)
            "newton" -> newtonF32(fa, fb, f0, f = s)
            else -> halleyF32(fa, fb, f0, f = s)
        },
    )
}

private fun verify(r: Found, index: Int, row: List<String>, single: Boolean, method: String) {
    val context = "${row[0]} $method ${if (single) "f32" else "f64"}"
    val round = { x: Double -> if (single) x.toFloat().toDouble() else x }
    require(r.x.isFinite() && r.lo <= r.x && r.x <= r.hi, "$context bracket")
    require(r.v.toRawBits() == round(evaluate(index, r.x).value).toRawBits(), "$context value")
    val width = if (r.stop == StopReason.EXACT_ZERO) 0.0 else r.hi - r.lo
    if (r.stop == StopReason.EXACT_ZERO) {
        require(r.v == 0.0, "$context exact")
    } else {
        val fLo = round(evaluate(index, r.lo).value)
        val fHi = round(evaluate(index, r.hi).value)
        require(fLo == 0.0 || fHi == 0.0 || Math.copySign(1.0, fLo) != Math.copySign(1.0, fHi), "$context sign")
        if (r.stop == StopReason.TOLERANCE) {
            val tolerance: Double = if (single) {
                val o = optionsDefaultF32()
                (o.xtol + o.rtol * abs(r.x.toFloat())).toDouble()
            } else {
                val o = optionsDefault()
                o.xtol + o.rtol * abs(r.x)
            }
            require(width <= tolerance, "$context tolerance")
        } else {
            val next = if (single) r.lo.toFloat().nextUp().toDouble() else r.lo.nextUp()
            require(r.hi == r.lo || r.hi == next, "$context progress")
        }
    }
    val root = row[6].toDouble()
    val h = row[10].toDouble()
    val slack = 2 * (if (single) root.toFloat().ulp.toDouble() else root.ulp)
    require(abs(r.x - root) <= width + h + slack, "$context oracle")
    for (col in listOf(8, 9)) {
        if (row[col] != "-") {
            val y = row[col].toDouble()
            require(abs(r.x - y) <= width + 2 * h + 8 * Math.ulp(1.0) * abs(y) + slack, "$context reference")
        }
    }
    require(r.iterations <= 100 && r.evaluations > 0, "$context counts")
}

private fun fromBits(value: String, single: Boolean): Double =
    if (single) java.lang.Float.intBitsToFloat(Integer.parseUnsignedInt(value, 16)).toDouble()
    else java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(value, 16))

private fun bits(value: Double, single: Boolean): String =
    if (single) String.format(Locale.ROOT, "%08x", value.toFloat().toRawBits())
    else String.format(Locale.ROOT, "%016x", value.toRawBits())

/** Bracket expansion: each C-library reference result (or error kind) must agree. */
private fun expansion(catalogFile: String): Int {
    var calls = 0
    for (line in Files.readAllLines(Path.of(catalogFile))) {
        val f = line.split("\t")
        if (f[0] != "E") continue
        val single = f[1] == "f32"
        val index = f[2].toInt()
        val expectedStatus = f[5].toInt()
        val a = fromBits(f[3], single)
        val b = fromBits(f[4], single)
        try {
            val values: List<Double>
            val evaluations: Long
            if (single) {
                val r = expandBracketF32(a.toFloat(), b.toFloat(), 2.0f, 60) { x -> evaluate(index, x.toDouble()).value.toFloat() }
                values = listOf(r.lo, r.hi, r.fLo, r.fHi).map { it.toDouble() }
                evaluations = r.evaluations
            } else {
                val r = expandBracket(a, b, factor = 2.0, maxSteps = 60) { x -> evaluate(index, x).value }
                values = listOf(r.lo, r.hi, r.fLo, r.fHi)
                evaluations = r.evaluations
            }
            require(expectedStatus == 0, "unexpected expansion success $index")
            for (j in 0 until 4) require(bits(values[j], single) == f[6 + j], "expansion bits $index")
            require(evaluations == f[10].toLong(), "expansion evaluations $index")
        } catch (error: RootsError) {
            require(error.kind.ordinal == expectedStatus, "expansion error $index")
        }
        calls++
    }
    require(calls == 408, "expansion coverage")
    return calls
}

/** Replays both fixture files through the Kotlin package and the bracket expansion results of the C library. */
fun runReplay(args: Array<String>) {
    val indices = HashMap<String, Int>()
    for (line in Files.readAllLines(Path.of(args[0]))) {
        val fields = line.split("\t")
        if (fields[0] == "P") indices[fields[2]] = fields[1].toInt()
    }
    require(indices.size == 204, "catalog size")
    var solves = 0
    var rows = 0
    for (single in listOf(false, true)) {
        val file = Path.of("tests/fixtures/" + if (single) "problems_f32.tsv" else "problems.tsv")
        for (line in Files.readAllLines(file)) {
            if (line.startsWith("#") || line.startsWith("id\t")) continue
            val row = line.split("\t")
            val index = indices[row[0]] ?: throw AssertionError(row[0])
            for (method in methods) {
                val derivative = method == "newton" || method == "halley"
                if (derivative && (row[5] == "-" || !evaluate(index, row[5].toDouble()).d1.isFinite())) continue
                val x0 = if (row[5] == "-") 0.0 else row[5].toDouble()
                val r = if (single) solveF32(method, index, row[3].toDouble(), row[4].toDouble(), x0)
                else solve(method, index, row[3].toDouble(), row[4].toDouble(), x0)
                verify(r, index, row, single, method)
                solves++
            }
            rows++
        }
    }
    require(rows == 397 && solves > 2400, "replay completeness")
    println("Kotlin expansion: ${expansion(args[0])} C-library reference results agree bit for bit")
    println("Kotlin replay: $rows fixture rows, $solves solves; properties and both references agree")
}
