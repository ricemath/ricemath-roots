package com.ricemath.roots.kotlin

import com.ricemath.roots.Roots

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

/** Runs [block], which must throw a [RootsError], and returns that error. */
private fun failure(block: () -> Unit): RootsError {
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
    require(noSign is RootsError.NoSignChange && noSign.kind == Roots.ErrorKind.NO_SIGN_CHANGE, "no sign change")
    require(noSign.lo == -1.0 && noSign.hi == 1.0 && noSign.fLo == 2.0 && noSign.fHi == 2.0, "no sign change fields")
    require(noSign.reason.isNotEmpty() && noSign.message!!.contains("NO_SIGN_CHANGE"), "no sign change text")

    val bad = failure { bisect(0.0, Double.NaN) { x -> x } }
    require(bad is RootsError.InvalidInput, "invalid input")
    val negative = failure { brent(0.0, 2.0, SolveOptions(-1.0, 0.0, 10)) { x -> x - 1 } }
    require(negative is RootsError.InvalidInput, "invalid option")

    val limit = failure { bisect(0.0, 2.0, SolveOptions(0.0, 0.0, 1)) { x -> x * x - 2 } }
    require(limit is RootsError.IterationLimit && limit.lo < limit.hi && limit.x.isFinite(), "iteration limit")

    val nan = failure { brent(0.0, 2.0) { Double.NaN } }
    require(nan is RootsError.NonFiniteValue, "non finite")
    val detail = failure { brentF32(-1.0f, 1.0f, detail = true) { x -> x * x + 1.0f } }
    require(detail is RootsError.NoSignChange && detail.lo == -1.0 && detail.hi == 1.0, "float error")
    val widen = failure { expandBracket(1.0, 2.0, factor = 0.5) { x -> x } }
    require(widen is RootsError.InvalidInput, "bad factor")

    // A fault in the user's own function is not a library error: it passes through unchanged.
    var passed = false
    try {
        brent(0.0, 2.0) { _ -> throw IllegalStateException("from the callback") }
    } catch (e: IllegalStateException) {
        passed = e.message == "from the callback"
    }
    require(passed, "callback exception")

    // The when over the sealed class is exhaustive without an else branch.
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
    require(names == listOf("no-sign-change", "invalid", "limit", "non-finite"), "exhaustive when")
    require(brent(0.0, 2.0) { x -> x * x - 2 }.root > 1.41, "process continues")
    require(statusName(Roots.ErrorKind.NO_SIGN_CHANGE).isNotEmpty() && version().isNotEmpty(), "names")
    println("Kotlin errors: 7 kinds and the callback fault checked; the process went on")
}
