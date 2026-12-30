package com.ricemath.roots.kotlin

import com.ricemath.roots.runReplay

/** Runs one test program: `coverage`, `errors`, `replay <catalog results file>` or `documentation`. */
fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> runCoverage()
        "errors" -> runErrors()
        "systems" -> runSystems()
        "replay" -> runReplay(arrayOf(args[1]))
        "documentation" -> runDocumentation()
        else -> throw IllegalArgumentException("unknown test: ${args.firstOrNull()}")
    }
}
