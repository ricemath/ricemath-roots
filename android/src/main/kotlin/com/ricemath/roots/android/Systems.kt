package com.ricemath.roots.android

/** Why a system run ended without an error. */
enum class SystemStopReason { RESIDUAL, STEP, NO_PROGRESS, EVALUATION_LIMIT }

/** Settings of a system search in double precision; [scale] and [step] are null or hold one value above 0 per unknown. */
class SystemOptions(
    val fTol: Double, val xTol: Double, val maxEvals: Long,
    val scale: DoubleArray? = null, val step: DoubleArray? = null,
)

/** Settings of a system search in single precision. */
class SystemOptionsF32(
    val fTol: Float, val xTol: Float, val maxEvals: Long,
    val scale: FloatArray? = null, val step: FloatArray? = null,
)

/** Result of a system search in double precision: the root [x], the residuals [f] there and the counters. */
class SystemResult(
    val x: DoubleArray, val f: DoubleArray, val stop: SystemStopReason, val residual: Double, val condition: Double,
    val iterations: Long, val evaluations: Long, val jacobianEvaluations: Long,
)

/** Result of a system search in single precision. */
class SystemResultF32(
    val x: FloatArray, val f: FloatArray, val stop: SystemStopReason, val residual: Float, val condition: Float,
    val iterations: Long, val evaluations: Long, val jacobianEvaluations: Long,
)

private fun finish(status: Int, d: DoubleArray, r: ByteArray) {
    if (status != 0) throw errorOf(status, d, r, null)
}

private fun system(status: Int, d: DoubleArray, r: ByteArray, o: DoubleArray): DoubleArray {
    finish(status, d, r)
    return o
}

private fun sys(o: DoubleArray) = SystemStopReason.values()[o[5].toInt() - 1]

/** Length of the work area that the native solver needs for [n] unknowns; 0 outside 1 to 50. */
fun systemWorkLen(n: Int): Long = Native.systemWorkLen(n)

/** The default system options of the native library (double precision). */
fun systemOptionsDefault(): SystemOptions {
    val o = DoubleArray(3)
    Native.systemOptionsDefault(o)
    return SystemOptions(o[0], o[1], o[2].toLong())
}

/** The default system options of the native library (single precision). */
fun systemOptionsDefaultF32(): SystemOptionsF32 {
    val o = DoubleArray(3)
    Native.systemOptionsDefaultF32(o)
    return SystemOptionsF32(o[0].toFloat(), o[1].toFloat(), o[2].toLong())
}

private fun SystemOptions.a() = doubleArrayOf(fTol, xTol, maxEvals.toDouble())
private fun SystemOptionsF32.a() = doubleArrayOf(fTol.toDouble(), xTol.toDouble(), maxEvals.toDouble())

/**
 * Solves F(x) = 0 from the start point [x0] (1 to 50 unknowns) with a difference Jacobian.
 * [f] reads x, writes the n residuals to its second argument and returns false to refuse the point.
 * An exception thrown by [f] stops the solve and reaches the caller unchanged.
 */
fun solveSystem(x0: DoubleArray, options: SystemOptions = systemOptionsDefault(), f: (DoubleArray, DoubleArray) -> Boolean): SystemResult {
    val x = x0.copyOf(); val fx = DoubleArray(x.size); val o = DoubleArray(6); val d = nanArray(7); val r = ByteArray(64)
    val s = Native.solveSystem(SystemFn { a, b -> f(a, b) }, x.size, x, fx, options.a(), options.scale, options.step, o, d, r)
    system(s, d, r, o)
    return SystemResult(x, fx, sys(o), o[0], o[1], o[2].toLong(), o[3].toLong(), o[4].toLong())
}

/** [solveSystem] with the Jacobian of the caller: [jac] writes the row-major n*n matrix, out[i*n+j] = dF_i/dx_j. */
fun solveSystemWithJacobian(
    x0: DoubleArray,
    options: SystemOptions = systemOptionsDefault(),
    jac: (DoubleArray, DoubleArray) -> Boolean,
    f: (DoubleArray, DoubleArray) -> Boolean,
): SystemResult {
    val x = x0.copyOf(); val fx = DoubleArray(x.size); val o = DoubleArray(6); val d = nanArray(7); val r = ByteArray(64)
    val s = Native.solveSystemWithJacobian(
        SystemFn { a, b -> f(a, b) }, SystemFn { a, b -> jac(a, b) }, x.size, x, fx, options.a(), options.scale, options.step, o, d, r,
    )
    system(s, d, r, o)
    return SystemResult(x, fx, sys(o), o[0], o[1], o[2].toLong(), o[3].toLong(), o[4].toLong())
}

/** [solveSystem] in single precision. */
fun solveSystemF32(x0: FloatArray, options: SystemOptionsF32 = systemOptionsDefaultF32(), f: (FloatArray, FloatArray) -> Boolean): SystemResultF32 {
    val x = x0.copyOf(); val fx = FloatArray(x.size); val o = DoubleArray(6); val d = nanArray(7); val r = ByteArray(64)
    val s = Native.solveSystemF32(SystemFnF32 { a, b -> f(a, b) }, x.size, x, fx, options.a(), options.scale, options.step, o, d, r)
    system(s, d, r, o)
    return SystemResultF32(x, fx, sys(o), o[0].toFloat(), o[1].toFloat(), o[2].toLong(), o[3].toLong(), o[4].toLong())
}

/** [solveSystemWithJacobian] in single precision. */
fun solveSystemWithJacobianF32(
    x0: FloatArray,
    options: SystemOptionsF32 = systemOptionsDefaultF32(),
    jac: (FloatArray, FloatArray) -> Boolean,
    f: (FloatArray, FloatArray) -> Boolean,
): SystemResultF32 {
    val x = x0.copyOf(); val fx = FloatArray(x.size); val o = DoubleArray(6); val d = nanArray(7); val r = ByteArray(64)
    val s = Native.solveSystemWithJacobianF32(
        SystemFnF32 { a, b -> f(a, b) }, SystemFnF32 { a, b -> jac(a, b) }, x.size, x, fx, options.a(), options.scale, options.step, o, d, r,
    )
    system(s, d, r, o)
    return SystemResultF32(x, fx, sys(o), o[0].toFloat(), o[1].toFloat(), o[2].toLong(), o[3].toLong(), o[4].toLong())
}
