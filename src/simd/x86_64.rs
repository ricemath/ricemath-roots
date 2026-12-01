//! AVX2 arithmetic follows the scalar expression tree, without contraction.
use core::arch::x86_64::*;
use crate::{Options, batch::kernel};

macro_rules! vector {
    ($name:ident, $t:ty, $lanes:literal, $set:ident, $load:ident, $store:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $sqrt:ident, $cmp:ident,
     $blend:ident, $andnot:ident, $casti:ident, $castf:ident, $iadd:ident, $isub:ident, $ione:ident) => {
        /// Propose full vectors, then use the reference kernel for the tail.
        ///
        /// # Safety
        /// The caller must ensure the processor supports AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $name<const INTERP: bool>(input: [&[$t]; 6], options: &Options<$t>, next: &mut [$t], code: &mut [u8]) {
            macro_rules! v { ($x:expr) => { $set($x) }; }
            macro_rules! abs { ($x:expr) => { $andnot(v!(-0.0), $x) }; }
            macro_rules! lt { ($a:expr, $b:expr) => { $cmp::<_CMP_LT_OQ>($a, $b) }; }
            macro_rules! le { ($a:expr, $b:expr) => { $cmp::<_CMP_LE_OQ>($a, $b) }; }
            macro_rules! eq { ($a:expr, $b:expr) => { $cmp::<_CMP_EQ_OQ>($a, $b) }; }
            macro_rules! pick { ($mask:expr, $yes:expr, $no:expr) => { $blend($no, $yes, $mask) }; }
            macro_rules! finite { ($x:expr) => { le!(abs!($x), v!(<$t>::MAX)) }; }
            macro_rules! max { ($a:expr, $b:expr) => { pick!($cmp::<_CMP_NGE_UQ>($a, $b), $b, $a) }; }
            macro_rules! min { ($a:expr, $b:expr) => { pick!($cmp::<_CMP_NLE_UQ>($a, $b), $b, $a) }; }
            macro_rules! mid { ($a:expr, $b:expr) => {{
                let m = $mul($add($a, $b), v!(0.5));
                pick!(finite!(m), m, $add($mul($a, v!(0.5)), $mul($b, v!(0.5))))
            }}; }
            macro_rules! up { ($x:expr) => {{
                let bits = $casti($x);
                let step = pick!(lt!(v!(0.0), $x), $castf($iadd(bits, $ione(1))), $castf($isub(bits, $ione(1))));
                let step = pick!(eq!($x, v!(0.0)), v!(<$t>::from_bits(1)), step);
                pick!($cmp::<_CMP_NLT_UQ>($x, v!(<$t>::INFINITY)), $x, step)
            }}; }
            let len = input.iter().map(|s| s.len()).chain([next.len(), code.len()]).min().unwrap_or(0);
            let full = len / $lanes * $lanes;
            let [a,b,c,fa,fb,fc] = input.map(|s| s.split_at(full).0.chunks_exact($lanes));
            let inputs = a.zip(b).zip(c).zip(fa).zip(fb).zip(fc);
            for ((((((a,b),c),fa),fb),fc),(out,codes)) in inputs.zip(next.chunks_exact_mut($lanes).zip(code.chunks_exact_mut($lanes))) {
                let [a,b,c,fa,fb,fc] = [a,b,c,fa,fb,fc].map(|s| {
                    // SAFETY: every chunk contains exactly one full vector.
                    unsafe { $load(s.as_ptr()) }
                });
                let lo = if INTERP { pick!(lt!(a,b), a,b) } else { a };
                let hi = if INTERP { pick!(lt!(a,b), b,a) } else { b };
                let x = pick!(le!(abs!(fa),abs!(fb)), a,b);
                let tol = $add(v!(options.xtol), $mul(v!(options.rtol),abs!(x)));
                let done = le!(abs!($sub(hi,lo)),tol);
                let middle = mid!(a,b);
                let stuck = if INTERP { eq!(up!(lo),hi) } else {
                    // Both ordered comparisons must hold, including for NaN inputs.
                    $cmp::<_CMP_EQ_OQ>($andnot(lt!(lo,middle),lt!(middle,hi)), v!(0.0))
                };
                let mut point = middle;
                if INTERP {
                    let scale = max!(max!(abs!(fa),abs!(fb)),abs!(fc));
                    let (ya,yb,yc) = ($div(fa,scale),$div(fb,scale),$div(fc,scale));
                    let xi = $div($sub(a,b),$sub(c,b));
                    let phi = $div($sub(ya,yb),$sub(yc,yb));
                    let candidate = $add($mul($div(ya,$sub(ya,yb)),$div(yc,$sub(yc,yb))),
                        $mul($mul($div($sub(c,a),$sub(b,a)),$div(ya,$sub(ya,yc))),$div(yb,$sub(yb,yc))));
                    let mut t = pick!(lt!(v!(0.0),xi), candidate,v!(0.5));
                    t = pick!(lt!(xi,v!(1.0)), t,v!(0.5));
                    t = pick!(lt!($sub(v!(1.0),$sqrt($sub(v!(1.0),xi))),phi), t,v!(0.5));
                    t = pick!(lt!(phi,$sqrt(xi)), t,v!(0.5));
                    t = pick!(finite!(candidate), t,v!(0.5));
                    t = pick!(lt!(v!(0.0),candidate), t,v!(0.5));
                    t = pick!(lt!(candidate,v!(1.0)), t,v!(0.5));
                    let margin = $mul($div(tol,$sub(hi,lo)),v!(0.5));
                    t = min!(max!(t,margin),$sub(v!(1.0),margin));
                    point = pick!(eq!(t,v!(0.5)),middle,$add($mul(a,$sub(v!(1.0),t)),$mul(b,t)));
                    let down = $andnot(v!(-0.0), v!(0.0));
                    let _ = down;
                    let neg_hi = _mm256_xor_si256($casti(hi),$casti(v!(-0.0)));
                    let down = $castf(_mm256_xor_si256($casti(up!($castf(neg_hi))),$casti(v!(-0.0))));
                    point = pick!(le!(point,lo),up!(lo),pick!(le!(hi,point),down,point));
                }
                let mut done_lanes = [0.0; $lanes];
                let mut stuck_lanes = [0.0; $lanes];
                // SAFETY: the local array has one full vector of writable elements.
                unsafe { $store(done_lanes.as_mut_ptr(), done) };
                // SAFETY: the local array has one full vector of writable elements.
                unsafe { $store(stuck_lanes.as_mut_ptr(), stuck) };
                // SAFETY: the output chunk contains one full vector.
                let old = unsafe { $load(out.as_ptr()) };
                point = pick!(done,old,pick!(stuck,old,point));
                // SAFETY: the output chunk contains one full vector of writable elements.
                unsafe { $store(out.as_mut_ptr(),point) };
                for ((code,done),stuck) in codes.iter_mut().zip(done_lanes).zip(stuck_lanes) {
                    *code = if done.to_bits() != 0 { kernel::TOLERANCE } else if stuck.to_bits() != 0 { kernel::NO_PROGRESS } else { kernel::CONTINUE };
                }
            }
            let tail = input.map(|s| s.split_at(full).1);
            let next = next.split_at_mut(full).1;
            let code = code.split_at_mut(full).1;
            if INTERP { kernel::chandrupatla_propose(tail, options,next,code); }
            else { let [a,b,_,fa,fb,_] = tail; kernel::bisect_propose([a,b,fa,fb],options,next,code); }
        }
    };
}
vector!(propose_f64, f64, 4, _mm256_set1_pd, _mm256_loadu_pd, _mm256_storeu_pd,
    _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd, _mm256_div_pd, _mm256_sqrt_pd, _mm256_cmp_pd,
    _mm256_blendv_pd, _mm256_andnot_pd, _mm256_castpd_si256, _mm256_castsi256_pd,
    _mm256_add_epi64, _mm256_sub_epi64, _mm256_set1_epi64x);
vector!(propose_f32, f32, 8, _mm256_set1_ps, _mm256_loadu_ps, _mm256_storeu_ps,
    _mm256_add_ps, _mm256_sub_ps, _mm256_mul_ps, _mm256_div_ps, _mm256_sqrt_ps, _mm256_cmp_ps,
    _mm256_blendv_ps, _mm256_andnot_ps, _mm256_castps_si256, _mm256_castsi256_ps,
    _mm256_add_epi32, _mm256_sub_epi32, _mm256_set1_epi32);
