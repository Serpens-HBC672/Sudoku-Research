//! Eight-lane masks for the two operations that exchange triads and configurations.
type Lanes = [u16; 8];

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
mod platform {
    use super::Lanes;
    use core::arch::x86_64::{
        __m128i, _mm_and_si128, _mm_loadu_si128, _mm_or_si128, _mm_storeu_si128,
    };

    #[inline]
    pub(super) fn intersect(configs: &mut Lanes, a: &Lanes, b: &Lanes, c: &Lanes) {
        // SSE2 is a compile-time target feature. Unaligned loads and stores
        // each access exactly the 16 bytes of a live array.
        unsafe {
            let load = |lanes: &Lanes| _mm_loadu_si128(lanes.as_ptr().cast::<__m128i>());
            let supported = _mm_and_si128(_mm_and_si128(load(a), load(b)), load(c));
            let remaining = _mm_and_si128(load(configs), supported);
            _mm_storeu_si128(configs.as_mut_ptr().cast::<__m128i>(), remaining);
        }
    }

    #[inline]
    pub(super) fn union(a: &Lanes, b: &Lanes) -> Lanes {
        let mut output = [0; 8];
        // SSE2 is enabled and each unaligned operand is a full 16-byte array.
        unsafe {
            let a = _mm_loadu_si128(a.as_ptr().cast::<__m128i>());
            let b = _mm_loadu_si128(b.as_ptr().cast::<__m128i>());
            _mm_storeu_si128(output.as_mut_ptr().cast::<__m128i>(), _mm_or_si128(a, b));
        }
        output
    }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod platform {
    use super::Lanes;
    use core::arch::aarch64::{vandq_u16, vld1q_u16, vorrq_u16, vst1q_u16};

    #[inline]
    pub(super) fn intersect(configs: &mut Lanes, a: &Lanes, b: &Lanes, c: &Lanes) {
        // NEON is enabled and each array has eight initialized u16 lanes.
        unsafe {
            let supported = vandq_u16(
                vandq_u16(vld1q_u16(a.as_ptr()), vld1q_u16(b.as_ptr())),
                vld1q_u16(c.as_ptr()),
            );
            let remaining = vandq_u16(vld1q_u16(configs.as_ptr()), supported);
            vst1q_u16(configs.as_mut_ptr(), remaining);
        }
    }

    #[inline]
    pub(super) fn union(a: &Lanes, b: &Lanes) -> Lanes {
        let mut output = [0; 8];
        // NEON is enabled and all loads and stores cover whole arrays.
        unsafe {
            vst1q_u16(
                output.as_mut_ptr(),
                vorrq_u16(vld1q_u16(a.as_ptr()), vld1q_u16(b.as_ptr())),
            );
        }
        output
    }
}

#[cfg(not(any(
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "aarch64", target_feature = "neon")
)))]
mod platform {
    use super::Lanes;

    pub(super) fn intersect(configs: &mut Lanes, a: &Lanes, b: &Lanes, c: &Lanes) {
        for (i, config) in configs.iter_mut().enumerate() {
            *config &= a[i] & b[i] & c[i];
        }
    }

    pub(super) fn union(a: &Lanes, b: &Lanes) -> Lanes {
        std::array::from_fn(|i| a[i] | b[i])
    }
}

#[inline]
pub(super) fn intersect(configs: &mut Lanes, a: &Lanes, b: &Lanes, c: &Lanes) {
    platform::intersect(configs, a, b, c);
}

#[inline]
pub(super) fn union(a: &Lanes, b: &Lanes) -> Lanes {
    platform::union(a, b)
}
