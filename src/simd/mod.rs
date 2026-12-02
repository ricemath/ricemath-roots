//! Runtime selection of proposal kernels; scalar kernels define the arithmetic.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
use crate::{Options, batch::kernel};
fn enabled() -> bool {
    #[cfg(all(
        any(
            target_arch = "x86_64",
            all(target_arch = "aarch64", target_feature = "neon")
        ),
        feature = "std"
    ))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            #[cfg(target_arch = "x86_64")]
            let supported =
                std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
            #[cfg(target_arch = "aarch64")]
            let supported = true;
            std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() != Ok("scalar") && supported
        })
    }
    #[cfg(not(all(
        any(
            target_arch = "x86_64",
            all(target_arch = "aarch64", target_feature = "neon")
        ),
        feature = "std"
    )))]
    {
        cfg!(all(target_arch = "x86_64", target_feature = "avx2"))
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if enabled() {
        if cfg!(target_arch = "aarch64") {
            "aarch64 neon"
        } else {
            "x86-64-v3 avx2"
        }
    } else {
        "scalar"
    }
}
macro_rules! dispatch {
    ($name:ident, $t:ty, $n:literal, $scalar:ident, $vector:ident, $interp:literal, $pattern:pat => $mapped:expr) => {
        pub(crate) fn $name(input: [&[$t]; $n], o: &Options<$t>, next: &mut [$t], code: &mut [u8]) {
            #[cfg(target_arch = "x86_64")]
            if enabled() {
                let $pattern = input;
                let mapped = $mapped;
                // SAFETY: runtime detection or target configuration guarantees AVX2.
                unsafe { x86_64::$vector::<$interp>(mapped, o, next, code) };
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if enabled() {
                let $pattern = input;
                let mapped = $mapped;
                // SAFETY: this module is compiled only with NEON enabled.
                unsafe { aarch64::$vector::<$interp>(mapped, o, next, code) };
                return;
            }
            kernel::$scalar(input, o, next, code);
        }
    };
}
dispatch!(bisect_propose_f64, f64, 4, bisect_propose, propose_f64, false, [a,b,fa,fb] => [a,b,a,fa,fb,fa]);
dispatch!(bisect_propose_f32, f32, 4, bisect_propose, propose_f32, false, [a,b,fa,fb] => [a,b,a,fa,fb,fa]);
dispatch!(chandrupatla_propose_f64, f64, 6, chandrupatla_propose, propose_f64, true, x => x);
dispatch!(chandrupatla_propose_f32, f32, 6, chandrupatla_propose, propose_f32, true, x => x);
