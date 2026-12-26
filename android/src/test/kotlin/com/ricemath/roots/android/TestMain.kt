package com.ricemath.roots.android

/** Runs one test program: `coverage`, `errors`, `systems`, `callbacks`, `threads`, `sources` or `replay <catalog results file>`. */
fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> runCoverage()
        "errors" -> runErrors()
        "systems" -> runSystems()
        "callbacks" -> runCallbacks()
        "threads" -> runThreads()
        "sources" -> runSources()
        "replay" -> runReplay(arrayOf(args[1]))
        else -> throw IllegalArgumentException("unknown test: ${args.firstOrNull()}")
    }
}
