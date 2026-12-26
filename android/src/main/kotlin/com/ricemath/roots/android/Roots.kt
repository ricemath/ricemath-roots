package com.ricemath.roots.android

/** Runs one native call; a nonzero status becomes the error of its kind. Returns the result array. */
private inline fun run(
    detail: Boolean,
    size: Int,
    plain: (DoubleArray) -> Int,
    detailed: (DoubleArray, DoubleArray, ByteArray) -> Int,
): DoubleArray {
    val out = DoubleArray(size)
    if (detail) {
        val d = nanArray(7)
        val r = ByteArray(64)
        val status = detailed(out, d, r)
        if (status != 0) throw errorOf(status, d, r, out)
    } else {
        val status = plain(out)
        if (status != 0) throw errorOf(status, null, null, out)
    }
    return out
}

private fun stop(code: Double) = StopReason.values()[code.toInt() - 1]
private fun SolveOptions.a() = doubleArrayOf(xtol, rtol, maxIter.toDouble())
private fun SolveOptionsF32.a() = doubleArrayOf(xtol.toDouble(), rtol.toDouble(), maxIter.toDouble())
private fun DoubleArray.r() = RootResult(this[0], this[1], this[2], this[3], this[4].toLong(), this[5].toLong(), stop(this[6]))
private fun DoubleArray.r32() =
    RootResultF32(this[0].toFloat(), this[1].toFloat(), this[2].toFloat(), this[3].toFloat(), this[4].toLong(), this[5].toLong(), stop(this[6]))
private fun DoubleArray.b() = BracketResult(this[0], this[1], this[2], this[3], this[4].toLong())
private fun DoubleArray.b32() = BracketResultF32(this[0].toFloat(), this[1].toFloat(), this[2].toFloat(), this[3].toFloat(), this[4].toLong())

private fun fn(f: (Double) -> Double) = DoubleFn { x -> f(x) }
private fun fn32(f: (Float) -> Float) = DoubleFnF32 { x -> f(x) }
private fun dfn(f: (Double) -> Slopes) = DerivFn { x, out -> f(x).let { out[0] = it.value; out[1] = it.d1; out[2] = it.d2 } }
private fun dfn32(f: (Float) -> SlopesF32) = DerivFnF32 { x, out -> f(x).let { out[0] = it.value; out[1] = it.d1; out[2] = it.d2 } }

/** The default options of the native library (double precision). */
fun optionsDefault(): SolveOptions {
    val o = DoubleArray(3)
    Native.optionsDefault(o)
    return SolveOptions(o[0], o[1], o[2].toLong())
}

/** The default options of the native library (single precision). */
fun optionsDefaultF32(): SolveOptionsF32 {
    val o = DoubleArray(3)
    Native.optionsDefaultF32(o)
    return SolveOptionsF32(o[0].toFloat(), o[1].toFloat(), o[2].toLong())
}

/** The version text of the native library. */
fun version(): String = Native.version()

/** The text name of an error kind, from the native library. */
fun statusName(kind: ErrorKind): String = Native.statusName(kind.ordinal)

/** Finds a root by halving the interval. With [detail] true the native `_detail` entry point is used. */
fun bisect(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    run(detail, 7, { Native.bisect(fn(f), a, b, options.a(), it) }, { o, d, r -> Native.bisectDetail(fn(f), a, b, options.a(), o, d, r) }).r()

/** Finds a root with Brent's method. */
fun brent(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    run(detail, 7, { Native.brent(fn(f), a, b, options.a(), it) }, { o, d, r -> Native.brentDetail(fn(f), a, b, options.a(), o, d, r) }).r()

/** Finds a root with few calls of the function. */
fun toms748(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    run(detail, 7, { Native.toms748(fn(f), a, b, options.a(), it) }, { o, d, r -> Native.toms748Detail(fn(f), a, b, options.a(), o, d, r) }).r()

/** Finds a root with Chandrupatla's method. */
fun chandrupatla(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    run(detail, 7, { Native.chandrupatla(fn(f), a, b, options.a(), it) }, { o, d, r -> Native.chandrupatlaDetail(fn(f), a, b, options.a(), o, d, r) }).r()

/** Finds a root with the ITP method. */
fun itp(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    run(detail, 7, { Native.itp(fn(f), a, b, options.a(), it) }, { o, d, r -> Native.itpDetail(fn(f), a, b, options.a(), o, d, r) }).r()

/** Finds a root with Ridders' method. */
fun ridders(a: Double, b: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Double): RootResult =
    run(detail, 7, { Native.ridders(fn(f), a, b, options.a(), it) }, { o, d, r -> Native.riddersDetail(fn(f), a, b, options.a(), o, d, r) }).r()

/** Finds a root with Newton's method, kept inside the interval. [x0] is the first guess. */
fun newton(a: Double, b: Double, x0: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Slopes): RootResult =
    run(detail, 7, { Native.newton(dfn(f), a, b, x0, options.a(), it) }, { o, d, r -> Native.newtonDetail(dfn(f), a, b, x0, options.a(), o, d, r) }).r()

/** Finds a root with Halley's method, kept inside the interval. [x0] is the first guess. */
fun halley(a: Double, b: Double, x0: Double, options: SolveOptions = optionsDefault(), detail: Boolean = false, f: (Double) -> Slopes): RootResult =
    run(detail, 7, { Native.halley(dfn(f), a, b, x0, options.a(), it) }, { o, d, r -> Native.halleyDetail(dfn(f), a, b, x0, options.a(), o, d, r) }).r()

/** Widens the interval around its centre until the function changes sign. */
fun expandBracket(a: Double, b: Double, factor: Double = 2.0, maxSteps: Long = 60, detail: Boolean = false, f: (Double) -> Double): BracketResult =
    run(detail, 5, { Native.expandBracket(fn(f), a, b, factor, maxSteps, it) }, { o, d, r -> Native.expandBracketDetail(fn(f), a, b, factor, maxSteps, o, d, r) }).b()

/** [bisect] in single precision. */
fun bisectF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    run(detail, 7, { Native.bisectF32(fn32(f), a, b, options.a(), it) }, { o, d, r -> Native.bisectDetailF32(fn32(f), a, b, options.a(), o, d, r) }).r32()

/** [brent] in single precision. */
fun brentF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    run(detail, 7, { Native.brentF32(fn32(f), a, b, options.a(), it) }, { o, d, r -> Native.brentDetailF32(fn32(f), a, b, options.a(), o, d, r) }).r32()

/** [toms748] in single precision. */
fun toms748F32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    run(detail, 7, { Native.toms748F32(fn32(f), a, b, options.a(), it) }, { o, d, r -> Native.toms748DetailF32(fn32(f), a, b, options.a(), o, d, r) }).r32()

/** [chandrupatla] in single precision. */
fun chandrupatlaF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    run(detail, 7, { Native.chandrupatlaF32(fn32(f), a, b, options.a(), it) }, { o, d, r -> Native.chandrupatlaDetailF32(fn32(f), a, b, options.a(), o, d, r) }).r32()

/** [itp] in single precision. */
fun itpF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    run(detail, 7, { Native.itpF32(fn32(f), a, b, options.a(), it) }, { o, d, r -> Native.itpDetailF32(fn32(f), a, b, options.a(), o, d, r) }).r32()

/** [ridders] in single precision. */
fun riddersF32(a: Float, b: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> Float): RootResultF32 =
    run(detail, 7, { Native.riddersF32(fn32(f), a, b, options.a(), it) }, { o, d, r -> Native.riddersDetailF32(fn32(f), a, b, options.a(), o, d, r) }).r32()

/** [newton] in single precision. */
fun newtonF32(a: Float, b: Float, x0: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> SlopesF32): RootResultF32 =
    run(detail, 7, { Native.newtonF32(dfn32(f), a, b, x0, options.a(), it) }, { o, d, r -> Native.newtonDetailF32(dfn32(f), a, b, x0, options.a(), o, d, r) }).r32()

/** [halley] in single precision. */
fun halleyF32(a: Float, b: Float, x0: Float, options: SolveOptionsF32 = optionsDefaultF32(), detail: Boolean = false, f: (Float) -> SlopesF32): RootResultF32 =
    run(detail, 7, { Native.halleyF32(dfn32(f), a, b, x0, options.a(), it) }, { o, d, r -> Native.halleyDetailF32(dfn32(f), a, b, x0, options.a(), o, d, r) }).r32()

/** [expandBracket] in single precision. */
fun expandBracketF32(a: Float, b: Float, factor: Float = 2.0f, maxSteps: Long = 60, detail: Boolean = false, f: (Float) -> Float): BracketResultF32 =
    run(detail, 5, { Native.expandBracketF32(fn32(f), a, b, factor, maxSteps, it) }, { o, d, r -> Native.expandBracketDetailF32(fn32(f), a, b, factor, maxSteps, o, d, r) }).b32()
