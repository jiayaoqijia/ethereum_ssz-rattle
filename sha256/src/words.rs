// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The operations of SHA-256 on one word, and on eight side by side.

use crate::laws::Word;

#[cfg(not(feature = "simd"))]
pub use crate::lanes::Lanes;
#[cfg(feature = "simd")]
pub use std::simd::u32x8 as Lanes;

impl Word for u32 {
    #[inline(always)]
    fn all(value: u32) -> u32 {
        value
    }

    #[inline(always)]
    fn plus(self, other: u32) -> u32 {
        self.wrapping_add(other)
    }

    #[inline(always)]
    fn differ(self, other: u32) -> u32 {
        self ^ other
    }

    #[inline(always)]
    fn choose(self, b: u32, c: u32) -> u32 {
        c ^ (self & (b ^ c))
    }

    #[inline(always)]
    fn most(self, b: u32, c: u32) -> u32 {
        (self & b) | (c & (self | b))
    }

    #[inline(always)]
    fn shift(self, by: u32) -> u32 {
        self >> by
    }

    #[inline(always)]
    fn turn(self, by: u32) -> u32 {
        self.rotate_right(by)
    }
}

impl Word for Lanes {
    #[inline(always)]
    fn all(value: u32) -> Lanes {
        Lanes::splat(value)
    }

    #[inline(always)]
    fn plus(self, other: Lanes) -> Lanes {
        self + other
    }

    #[inline(always)]
    fn differ(self, other: Lanes) -> Lanes {
        self ^ other
    }

    #[inline(always)]
    fn choose(self, b: Lanes, c: Lanes) -> Lanes {
        c ^ (self & (b ^ c))
    }

    #[inline(always)]
    fn most(self, b: Lanes, c: Lanes) -> Lanes {
        (self & b) | (c & (self | b))
    }

    #[inline(always)]
    fn shift(self, by: u32) -> Lanes {
        self >> by
    }

    #[inline(always)]
    fn turn(self, by: u32) -> Lanes {
        self >> by | self << 32u32.wrapping_sub(by)
    }
}
