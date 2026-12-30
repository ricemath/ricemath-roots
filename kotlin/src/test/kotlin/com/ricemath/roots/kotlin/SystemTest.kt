package com.ricemath.roots.kotlin

import java.nio.file.Files
import java.nio.file.Path

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun column(name: String, col: Int): DoubleArray {
    for (line in Files.readAllLines(Path.of("tests/systems_data/systems.tsv"))) {
        val c = line.split("\t")
        if (c[0] != name) continue
        return c[col].split(";").filter { it.isNotEmpty() }.map { it.toDouble() }.toDoubleArray()
    }
    throw AssertionError(name)
}

private fun close(a: DoubleArray, b: DoubleArray, tol: Double) = a.size == b.size && a.indices.all { Math.abs(a[it] - b[it]) < tol }

/** Replays the reference systems of the Java test, then the error cases. */
fun runSystems() {
    val o = systemOptionsDefault()
    require(o.maxEvals > 0 && o.fTol > 0, "default options")
    require(systemWorkLen(2) == 30L && systemWorkLen(0) == 0L, "work length")
    val start = column("rosenbrock", 2)
    val root = column("rosenbrock", 4)
    val f = { x: DoubleArray, out: DoubleArray -> out[0] = 10 * (x[1] - x[0] * x[0]); out[1] = 1 - x[0]; true }
    val jac = { x: DoubleArray, out: DoubleArray -> out[0] = -20 * x[0]; out[1] = 10.0; out[2] = -1.0; out[3] = 0.0; true }
    require(close(solveSystem(start, o, f).x, root, 1e-9), "rosenbrock")
    val with = solveSystemWithJacobian(start, o, jac, f)
    require(close(with.x, root, 1e-9) && with.jacobianEvaluations > 0, "rosenbrock jacobian")
    val c64 = column("circle_hyperbola", 4)
    val s32 = column("circle_hyperbola", 2).map { it.toFloat() }.toFloatArray()
    val g = { x: FloatArray, out: FloatArray -> out[0] = x[0] * x[0] + x[1] * x[1] - 4f; out[1] = x[0] * x[1] - 1f; true }
    val gj = { x: FloatArray, out: FloatArray -> out[0] = 2 * x[0]; out[1] = 2 * x[1]; out[2] = x[1]; out[3] = x[0]; true }
    val r32 = solveSystemF32(s32, f = g)
    val j32 = solveSystemWithJacobianF32(s32, jac = gj, f = g)
    for (i in 0..1) {
        require(Math.abs(r32.x[i] - c64[i]) < 1e-3, "circle f32")
        require(Math.abs(j32.x[i] - c64[i]) < 1e-3, "circle f32 jacobian")
    }
    require(systemOptionsDefaultF32().maxEvals > 0, "default f32 options")

    val empty = try { solveSystem(DoubleArray(0), o, f); null } catch (e: RootsError) { e }
    require(empty is RootsError.InvalidInput, "start of length 0 names the kind")
    val refused = try { solveSystem(doubleArrayOf(1.0, 1.0), o) { _, _ -> false }; null } catch (e: RootsError) { e }
    require(refused is RootsError.InvalidInput, "refused point kind")
    val kept = try {
        solveSystem(doubleArrayOf(1.0, 1.0), o) { _, _ -> throw ArithmeticException("callback") }
        null
    } catch (e: ArithmeticException) { e }
    require(kept != null && kept.message == "callback", "callback exception kept")
    println("Kotlin systems: reference file replayed, invalid input and callback exception tested")
}
