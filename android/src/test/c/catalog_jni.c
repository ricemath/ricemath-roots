/* Test helper: evaluates a function of the shared test catalog of the C library from the JVM. */
#include <jni.h>
#include <stdint.h>

extern void rm_roots_catalog_fd2(double x, void *ctx, double *value, double *d1, double *d2);

JNIEXPORT void JNICALL Java_com_ricemath_roots_android_CatalogNative_evaluate(JNIEnv *env, jclass cls,
    jint index, jdouble x, jdoubleArray out) {
    uint32_t i = (uint32_t)index;
    double v[3];
    (void)cls;
    rm_roots_catalog_fd2(x, &i, &v[0], &v[1], &v[2]);
    (*env)->SetDoubleArrayRegion(env, out, 0, 3, v);
}
