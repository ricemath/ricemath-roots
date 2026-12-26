package com.ricemath.roots.android

/** Why a successful search stopped. */
enum class StopReason { EXACT_ZERO, TOLERANCE, NO_PROGRESS }

/** Settings of a search in double precision. [xtol] is in the unit of x; [rtol] has no unit. */
data class SolveOptions(val xtol: Double, val rtol: Double, val maxIter: Long)

/** Settings of a search in single precision. */
data class SolveOptionsF32(val xtol: Float, val rtol: Float, val maxIter: Long)

/** Result of a solver in double precision. */
data class RootResult(
    val root: Double, val value: Double, val lo: Double, val hi: Double,
    val iterations: Long, val evaluations: Long, val stop: StopReason,
)

/** Result of a solver in single precision. */
data class RootResultF32(
    val root: Float, val value: Float, val lo: Float, val hi: Float,
    val iterations: Long, val evaluations: Long, val stop: StopReason,
)

/** Interval with a sign change, found by [expandBracket]. */
data class BracketResult(val lo: Double, val hi: Double, val fLo: Double, val fHi: Double, val evaluations: Long)

/** Interval with a sign change, in single precision. */
data class BracketResultF32(val lo: Float, val hi: Float, val fLo: Float, val fHi: Float, val evaluations: Long)

/** Value, first and second derivative of a function at one point. */
data class Slopes(val value: Double, val d1: Double, val d2: Double = 0.0)

/** Value, first and second derivative in single precision. */
data class SlopesF32(val value: Float, val d1: Float, val d2: Float = 0.0f)

/** Kind of an error of the library; the position is the status code of the C header. */
enum class ErrorKind { OK, NO_SIGN_CHANGE, NON_FINITE_VALUE, INVALID_INPUT, ITERATION_LIMIT, NULL_POINTER, PANIC, UNKNOWN_ERROR, OVERFLOW }

/**
 * Error of the library. Each kind of error is one subclass, so a `when` over it is complete.
 * Numeric fields that the error does not use are NaN.
 */
sealed class RootsError(
    val kind: ErrorKind,
    val x: Double,
    val value: Double,
    val lo: Double,
    val hi: Double,
    val fLo: Double,
    val fHi: Double,
    val reason: String,
) : RuntimeException(if (reason.isEmpty()) kind.name else "${kind.name}: $reason") {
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

    /** The fields of an error as the native layer wrote them. */
    class Detail(val kind: ErrorKind, val v: DoubleArray, val reason: String)

    protected constructor(d: Detail) : this(d.kind, d.v[1], d.v[2], d.v[3], d.v[4], d.v[5], d.v[6], d.reason)
}

/** Double precision function of one variable. */
fun interface DoubleFn { fun call(x: Double): Double }

/** Single precision function of one variable. */
fun interface DoubleFnF32 { fun call(x: Float): Float }

/** Function with derivatives: writes value, first and second derivative to out[0], out[1], out[2]. */
fun interface DerivFn { fun call(x: Double, out: DoubleArray) }

/** Single precision function with derivatives. */
fun interface DerivFnF32 { fun call(x: Float, out: FloatArray) }

/** System function: reads x, writes the residuals (or the row-major Jacobian) to out, returns false to refuse the point. */
fun interface SystemFn { fun call(x: DoubleArray, out: DoubleArray): Boolean }

/** Single precision system function. */
fun interface SystemFnF32 { fun call(x: FloatArray, out: FloatArray): Boolean }

internal fun nanArray(n: Int) = DoubleArray(n) { Double.NaN }

internal fun errorOf(status: Int, detail: DoubleArray?, reason: ByteArray?, fallback: DoubleArray?): RootsError {
    val kind = ErrorKind.values().getOrElse(status) { ErrorKind.UNKNOWN_ERROR }
    val v = detail?.copyOf() ?: nanArray(7)
    if (detail == null && fallback != null && kind == ErrorKind.ITERATION_LIMIT) {
        v[1] = fallback[0]; v[3] = fallback[2]; v[4] = fallback[3]
    }
    var end = 0
    while (reason != null && end < reason.size && reason[end].toInt() != 0) end++
    val d = RootsError.Detail(kind, v, if (reason == null) "" else String(reason, 0, end, Charsets.UTF_8))
    return when (kind) {
        ErrorKind.NO_SIGN_CHANGE -> RootsError.NoSignChange(d)
        ErrorKind.NON_FINITE_VALUE -> RootsError.NonFiniteValue(d)
        ErrorKind.INVALID_INPUT -> RootsError.InvalidInput(d)
        ErrorKind.ITERATION_LIMIT -> RootsError.IterationLimit(d)
        ErrorKind.NULL_POINTER -> RootsError.NullPointer(d)
        ErrorKind.PANIC -> RootsError.Panic(d)
        else -> RootsError.UnknownError(d)
    }
}
