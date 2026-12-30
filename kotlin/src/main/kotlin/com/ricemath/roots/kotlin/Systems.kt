package com.ricemath.roots.kotlin

import com.ricemath.roots.Roots as JavaRoots

/** Why a system run ended without an error. */
enum class SystemStopReason { RESIDUAL, STEP, NO_PROGRESS, EVALUATION_LIMIT }

/**
 * Settings of a system search in double precision. [fTol] and [xTol] are in the units of the residuals and of x.
 * [scale] and [step] are null or hold one value above 0 per unknown.
 */
data class SystemOptions(
    val fTol: Double,
    val xTol: Double,
    val maxEvals: Long,
    val scale: DoubleArray? = null,
    val step: DoubleArray? = null,
)

/** Settings of a system search in single precision. */
data class SystemOptionsF32(
    val fTol: Float,
    val xTol: Float,
    val maxEvals: Long,
    val scale: FloatArray? = null,
    val step: FloatArray? = null,
)

/** Result of a system search in double precision: the root [x], the residuals [f] there and the counters. */
data class SystemResult(
    val x: DoubleArray,
    val f: DoubleArray,
    val stop: SystemStopReason,
    val residual: Double,
    val condition: Double,
    val iterations: Long,
    val evaluations: Long,
    val jacobianEvaluations: Long,
)

/** Result of a system search in single precision. */
data class SystemResultF32(
    val x: FloatArray,
    val f: FloatArray,
    val stop: SystemStopReason,
    val residual: Float,
    val condition: Float,
    val iterations: Long,
    val evaluations: Long,
    val jacobianEvaluations: Long,
)

private fun JavaRoots.SystemOptions.k() = SystemOptions(fTol(), xTol(), maxEvals(), scale(), step())
private fun SystemOptions.j() = JavaRoots.SystemOptions(fTol, xTol, maxEvals, scale, step)
private fun JavaRoots.SystemOptionsF32.k() = SystemOptionsF32(fTol(), xTol(), maxEvals(), scale(), step())
private fun SystemOptionsF32.j() = JavaRoots.SystemOptionsF32(fTol, xTol, maxEvals, scale, step)
private fun JavaRoots.SystemRoot.k() =
    SystemResult(x(), f(), SystemStopReason.valueOf(stop().name), residual(), condition(), iterations(), evaluations(), jacobianEvaluations())
private fun JavaRoots.SystemRootF32.k() =
    SystemResultF32(x(), f(), SystemStopReason.valueOf(stop().name), residual(), condition(), iterations(), evaluations(), jacobianEvaluations())

private fun sfn(f: (DoubleArray, DoubleArray) -> Boolean) = JavaRoots.SystemFunction { x, out -> f(x, out) }
private fun sfn32(f: (FloatArray, FloatArray) -> Boolean) = JavaRoots.SystemFunctionF32 { x, out -> f(x, out) }

/** Length of the work area that the native solver needs for [n] unknowns; 0 for n = 0. */
fun systemWorkLen(n: Int): Long = JavaRoots.systemWorkLen(n)

/** The default system options of the native library (double precision). */
fun systemOptionsDefault(): SystemOptions = JavaRoots.systemOptionsDefault().k()

/** The default system options of the native library (single precision). */
fun systemOptionsDefaultF32(): SystemOptionsF32 = JavaRoots.systemOptionsDefaultF32().k()

/**
 * Solves F(x) = 0 from the start point [x0] (1 to 50 unknowns) with a difference Jacobian.
 * [f] reads x, writes the n residuals to its second argument and returns false to refuse the point.
 * An exception thrown by [f] stops the solve and reaches the caller unchanged.
 */
fun solveSystem(x0: DoubleArray, options: SystemOptions = systemOptionsDefault(), f: (DoubleArray, DoubleArray) -> Boolean): SystemResult =
    guard { JavaRoots.solveSystem(sfn(f), x0, options.j()).k() }

/** [solveSystem] with the Jacobian of the caller: [jac] writes the row-major n*n matrix, out[i*n+j] = dF_i/dx_j. */
fun solveSystemWithJacobian(
    x0: DoubleArray,
    options: SystemOptions = systemOptionsDefault(),
    jac: (DoubleArray, DoubleArray) -> Boolean,
    f: (DoubleArray, DoubleArray) -> Boolean,
): SystemResult = guard { JavaRoots.solveSystemWithJacobian(sfn(f), sfn(jac), x0, options.j()).k() }

/** [solveSystem] in single precision. */
fun solveSystemF32(x0: FloatArray, options: SystemOptionsF32 = systemOptionsDefaultF32(), f: (FloatArray, FloatArray) -> Boolean): SystemResultF32 =
    guard { JavaRoots.solveSystem(sfn32(f), x0, options.j()).k() }

/** [solveSystemWithJacobian] in single precision. */
fun solveSystemWithJacobianF32(
    x0: FloatArray,
    options: SystemOptionsF32 = systemOptionsDefaultF32(),
    jac: (FloatArray, FloatArray) -> Boolean,
    f: (FloatArray, FloatArray) -> Boolean,
): SystemResultF32 = guard { JavaRoots.solveSystemWithJacobian(sfn32(f), sfn32(jac), x0, options.j()).k() }
