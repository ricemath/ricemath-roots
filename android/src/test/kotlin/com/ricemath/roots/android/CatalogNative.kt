package com.ricemath.roots.android

/** Test helper: the catalog functions of the C library, reached through JNI. */
object CatalogNative {
    init {
        System.loadLibrary("ricemath_roots_catalog_jni")
    }

    @JvmStatic external fun evaluate(index: Int, x: Double, out: DoubleArray)
}
