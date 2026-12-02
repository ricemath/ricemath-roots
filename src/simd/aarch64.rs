//! NEON proposals preserve the scalar expression tree.
use crate::{Options, batch::kernel};
#[cfg(test)]
mod tests {
    #[cfg(not(feature = "std"))]
    extern crate std;
    use super::*;
    macro_rules! differential {
        ($test:ident, $t:ty, $bits:ty, $vector:ident) => {
            #[test]
            fn $test() {
                let mut seed = 0x7654_3210_u32;
                let mut random = || {
                    seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5;
                    let bits = <$bits>::from(seed);
                    <$t>::from_bits(bits.wrapping_mul(<$bits>::MAX / <$bits>::from(u32::MAX)))
                };
                let special = [0.0,-0.0,<$t>::from_bits(1),-<$t>::from_bits(1),
                    <$t>::MIN_POSITIVE,<$t>::MAX,-<$t>::MAX,1.0,2.0,
                    <$t as crate::Float>::next_up(1.0),<$t as crate::Float>::next_down(2.0),
                    <$t>::INFINITY,-<$t>::INFINITY,<$t>::NAN];
                for n in 1..=9 {
                    for iteration in 0..(100_000_usize.div_ceil(n) + special.len()) {
                        let state: [[$t;9];6] = core::array::from_fn(|j| core::array::from_fn(|i| {
                            if iteration < special.len() { special[(iteration+i+j)%special.len()] }
                            else { random() }
                        }));
                        let input = state.each_ref().map(|s| &s[..n]);
                        let mut options = Options::default();
                        if iteration % 2 == 0 { options.xtol = 0.0; options.rtol = 0.0; }
                        for interpolate in [false,true] {
                            let (mut want, mut got) = ([13.0;9],[13.0;9]);
                            let (mut wc,mut gc) = ([255;9],[255;9]);
                            let [a,b,_,fa,fb,_] = input;
                            if interpolate { kernel::chandrupatla_propose(input,&options,&mut want[..n],&mut wc[..n]); }
                            else { kernel::bisect_propose([a,b,fa,fb],&options,&mut want[..n],&mut wc[..n]); }
                            if interpolate {
                                // SAFETY: NEON is enabled for this module; all slices have n elements.
                                unsafe { $vector::<true>(input,&options,&mut got[..n],&mut gc[..n]) };
                            } else {
                                // SAFETY: NEON is enabled for this module; all slices have n elements.
                                unsafe { $vector::<false>(input,&options,&mut got[..n],&mut gc[..n]) };
                            }
                            assert_eq!(gc,wc,"n={n}, iteration={iteration}, interpolate={interpolate}");
                            assert_eq!(got.map(<$t>::to_bits),want.map(<$t>::to_bits),"n={n}, iteration={iteration}, interpolate={interpolate}, state={state:?}");
                        }
                    }
                }
            }
        };
    }
    differential!(random_f64, f64, u64, propose_f64);
    differential!(random_f32, f32, u32, propose_f32);
}
