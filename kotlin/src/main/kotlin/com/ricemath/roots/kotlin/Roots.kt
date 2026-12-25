package com.ricemath.roots.kotlin

import com.ricemath.roots.Roots as JavaRoots

/** Why a successful search stopped. */
enum class StopReason { EXACT_ZERO, TOLERANCE, NO_PROGRESS }

/** Settings of a search in double precision. [xtol] is in the unit of x; [rtol] has no unit. */
data class SolveOptions(val xtol: Double, val rtol: Double, val maxIter: Long)

/** Settings of a search in single precision. */
data class SolveOptionsF32(val xtol: Float, val rtol: Float, val maxIter: Long)

/** Result of a solver in double precision. */
data class RootResult(
    val root: Double,
    val value: Double,
    val lo: Double,
    val hi: Double,
    val iterations: Long,
    val evaluations: Long,
    val stop: StopReason,
)

/** Result of a solver in single precision. */
data class RootResultF32(
    val root: Float,
    val value: Float,
    val lo: Float,
    val hi: Float,
    val iterations: Long,
    val evaluations: Long,
    val stop: StopReason,
)

/** Interval with a sign change, found by [expandBracket]. */
data class BracketResult(val lo: Double, val hi: Double, val fLo: Double, val fHi: Double, val evaluations: Long)

/** Interval with a sign change, in single precision. */
data class BracketResultF32(val lo: Float, val hi: Float, val fLo: Float, val fHi: Float, val evaluations: Long)

/** Value, first and second derivative of a function at one point. */
data class Slopes(val value: Double, val d1: Double, val d2: Double = 0.0)

/** Value, first and second derivative in single precision. */
data class SlopesF32(val value: Float, val d1: Float, val d2: Float = 0.0f)

/**
 * Error of the library. Each kind of error is one subclass, so a `when` over it is complete.
 * Numeric fields that the error does not use are NaN.
 */
sealed class RootsError(
    val kind: JavaRoots.ErrorKind,
    val x: Double,
    val value: Double,
    val lo: Double,
    val hi: Double,
    val fLo: Double,
    val fHi: Double,
    val reason: String,
    message: String,
) : RuntimeException(message) {
    /** The function has the same sign at both ends of the interval. */
    class NoSignChange(d: Detail) : RootsError(d)

    /** The function returned NaN or infinity. */
    class NonFiniteValue(d: Detail) : RootsError(d)

    /** An argument or an option is not valid. */
    class InvalidInput(d: Detail) : RootsError(d)

    /** The search used all its iterations; [x], [lo] and [hi] hold the best estimate. */
    class IterationLimit(d: Detail) : RootsError(d)

    /** A required argument is missing. */
    class NullPointer(d: Detail) : RootsError(d)

    /** The native library stopped on an internal fault. */
    class Panic(d: Detail) : RootsError(d)

    /** The native library returned an error that this package does not know. */
    class UnknownError(d: Detail) : RootsError(d)

    /** The fields of an error, as read from the Java binding. */
    class Detail(val source: JavaRoots.RootsException)

    protected constructor(d: Detail) : this(
        d.source.kind, d.source.x, d.source.value, d.source.lo, d.source.hi,
        d.source.fLo, d.source.fHi, d.source.reason, d.source.message ?: d.source.kind.name,
    )
}

internal fun translate(e: JavaRoots.RootsException): RootsError {
    val d = RootsError.Detail(e)
    return when (e.kind) {
        JavaRoots.ErrorKind.NO_SIGN_CHANGE -> RootsError.NoSignChange(d)
        JavaRoots.ErrorKind.NON_FINITE_VALUE -> RootsError.NonFiniteValue(d)
        JavaRoots.ErrorKind.INVALID_INPUT -> RootsError.InvalidInput(d)
        JavaRoots.ErrorKind.ITERATION_LIMIT -> RootsError.IterationLimit(d)
        JavaRoots.ErrorKind.NULL_POINTER -> RootsError.NullPointer(d)
        JavaRoots.ErrorKind.PANIC -> RootsError.Panic(d)
        else -> RootsError.UnknownError(d)
    }
}

internal inline fun <T> guard(block: () -> T): T =
    try {
        block()
    } catch (e: JavaRoots.RootsException) {
        throw translate(e)
    }

private fun stop(s: JavaRoots.Stop) = StopReason.valueOf(s.name)

private fun JavaRoots.Options.k() = SolveOptions(xtol(), rtol(), maxIter())
private fun SolveOptions.j() = JavaRoots.Options(xtol, rtol, maxIter)
private fun JavaRoots.OptionsF32.k() = SolveOptionsF32(xtol(), rtol(), maxIter())
private fun SolveOptionsF32.j() = JavaRoots.OptionsF32(xtol, rtol, maxIter)
private fun JavaRoots.Result.k() = RootResult(root(), value(), lo(), hi(), iterations(), evaluations(), stop(stop()))
private fun JavaRoots.ResultF32.k() = RootResultF32(root(), value(), lo(), hi(), iterations(), evaluations(), stop(stop()))
private fun JavaRoots.Bracket.k() = BracketResult(lo(), hi(), fLo(), fHi(), evaluations())
private fun JavaRoots.BracketF32.k() = BracketResultF32(lo(), hi(), fLo(), fHi(), evaluations())

private fun fn(f: (Double) -> Double) = JavaRoots.Function { x -> f(x) }
private fun fn32(f: (Float) -> Float) = JavaRoots.FloatFunction { x: Float -> f(x) }
private fun dfn(f: (Double) -> Slopes) = JavaRoots.DerivativeFunction { x ->
    f(x).let { JavaRoots.Derivatives(it.value, it.d1, it.d2) }
}
private fun dfn32(f: (Float) -> SlopesF32) = JavaRoots.FloatDerivativeFunction { x ->
    f(x).let { JavaRoots.DerivativesF32(it.value, it.d1, it.d2) }
}

/** The default options of the native library (double precision). */
fun optionsDefault(): SolveOptions = JavaRoots.optionsDefault().k()

/** The default options of the native library (single precision). */
fun optionsDefaultF32(): SolveOptionsF32 = JavaRoots.optionsDefaultF32().k()

/** The version text of the native library. */
fun version(): String = JavaRoots.version()

/** The text name of an error kind, from the native library. */
fun statusName(kind: JavaRoots.ErrorKind): String = JavaRoots.statusName(kind)

/** Finds a root by halving the interval. With [detail] true the native `_detail` entry point is used. */
fun bisect(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    guard { (if (detail) JavaRoots.bisectDetail(fn(f), a, b, options.j()) else JavaRoots.bisect(fn(f), a, b, options.j())).k() }

/** Finds a root with Brent's method. */
fun brent(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    guard { (if (detail) JavaRoots.brentDetail(fn(f), a, b, options.j()) else JavaRoots.brent(fn(f), a, b, options.j())).k() }

/** Finds a root with few calls of the function. */
fun toms748(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    guard { (if (detail) JavaRoots.toms748Detail(fn(f), a, b, options.j()) else JavaRoots.toms748(fn(f), a, b, options.j())).k() }

/** Finds a root with Chandrupatla's method. */
fun chandrupatla(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    guard { (if (detail) JavaRoots.chandrupatlaDetail(fn(f), a, b, options.j()) else JavaRoots.chandrupatla(fn(f), a, b, options.j())).k() }

/** Finds a root with the ITP method. */
fun itp(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    guard { (if (detail) JavaRoots.itpDetail(fn(f), a, b, options.j()) else JavaRoots.itp(fn(f), a, b, options.j())).k() }

/** Finds a root with Ridders' method. */
fun ridders(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    guard { (if (detail) JavaRoots.riddersDetail(fn(f), a, b, options.j()) else JavaRoots.ridders(fn(f), a, b, options.j())).k() }

/** Finds a root with Newton's method, kept inside the interval. [x0] is the first guess. */
fun newton(a: Double, b: Double, x0: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Slopes): RootResult =
    guard { (if (detail) JavaRoots.newtonDetail(dfn(f), a, b, x0, options.j()) else JavaRoots.newton(dfn(f), a, b, x0, options.j())).k() }

/** Finds a root with Halley's method, kept inside the interval. [x0] is the first guess. */
fun halley(a: Double, b: Double, x0: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Slopes): RootResult =
    guard { (if (detail) JavaRoots.halleyDetail(dfn(f), a, b, x0, options.j()) else JavaRoots.halley(dfn(f), a, b, x0, options.j())).k() }

/** Widens the interval around its centre until the function changes sign. */
fun expandBracket(a: Double, b: Double, factor: Double = 2.0, maxSteps: Long = 60, detail: Boolean = false, f: (Double) -> Double): BracketResult =
    guard { (if (detail) JavaRoots.expandBracketDetail(fn(f), a, b, factor, maxSteps) else JavaRoots.expandBracket(fn(f), a, b, factor, maxSteps)).k() }

/** [bisect] in single precision. */
fun bisectF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    guard { (if (detail) JavaRoots.bisectDetail(fn32(f), a, b, options.j()) else JavaRoots.bisect(fn32(f), a, b, options.j())).k() }

/** [brent] in single precision. */
fun brentF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    guard { (if (detail) JavaRoots.brentDetail(fn32(f), a, b, options.j()) else JavaRoots.brent(fn32(f), a, b, options.j())).k() }

/** [toms748] in single precision. */
fun toms748F32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    guard { (if (detail) JavaRoots.toms748Detail(fn32(f), a, b, options.j()) else JavaRoots.toms748(fn32(f), a, b, options.j())).k() }

/** [chandrupatla] in single precision. */
fun chandrupatlaF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    guard { (if (detail) JavaRoots.chandrupatlaDetail(fn32(f), a, b, options.j()) else JavaRoots.chandrupatla(fn32(f), a, b, options.j())).k() }

/** [itp] in single precision. */
fun itpF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    guard { (if (detail) JavaRoots.itpDetail(fn32(f), a, b, options.j()) else JavaRoots.itp(fn32(f), a, b, options.j())).k() }

/** [ridders] in single precision. */
fun riddersF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    guard { (if (detail) JavaRoots.riddersDetail(fn32(f), a, b, options.j()) else JavaRoots.ridders(fn32(f), a, b, options.j())).k() }

/** [newton] in single precision. */
fun newtonF32(a: Float, b: Float, x0: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> SlopesF32): RootResultF32 =
    guard { (if (detail) JavaRoots.newtonDetail(dfn32(f), a, b, x0, options.j()) else JavaRoots.newton(dfn32(f), a, b, x0, options.j())).k() }

/** [halley] in single precision. */
fun halleyF32(a: Float, b: Float, x0: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> SlopesF32): RootResultF32 =
    guard { (if (detail) JavaRoots.halleyDetail(dfn32(f), a, b, x0, options.j()) else JavaRoots.halley(dfn32(f), a, b, x0, options.j())).k() }

/** [expandBracket] in single precision. */
fun expandBracketF32(a: Float, b: Float, factor: Float = 2.0f, maxSteps: Long = 60, detail: Boolean = false, f: (Float) -> Float): BracketResultF32 =
    guard { (if (detail) JavaRoots.expandBracketDetail(fn32(f), a, b, factor, maxSteps) else JavaRoots.expandBracket(fn32(f), a, b, factor, maxSteps)).k() }
