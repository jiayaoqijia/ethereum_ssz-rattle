// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// SHA-256's compression function (FIPS 180-4), written once for a single word and for eight side by side.

use crate::laws::{Compression, Word};

pub(crate) const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub(crate) const START: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// The schedule of the second block of every 64-byte message, which holds a one
/// bit, zeros and the length.
pub(crate) const PADDING: [u32; 64] = [
    0xc28a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf374,
    0x649b69c1, 0xf0fe4786, 0x0fe1edc6, 0x240cf254, 0x4fe9346f, 0x6cc984be, 0x61b9411e, 0x16f988fa,
    0xf2c65152, 0xa88e5a6d, 0xb019fc65, 0xb9d99ec7, 0x9a1231c3, 0xe70eeaa0, 0xfdb1232b, 0xc7353eb0,
    0x3069bad5, 0xcb976d5f, 0x5a0f118f, 0xdc1eeefd, 0x0a35b689, 0xde0b7a04, 0x58f4ca9d, 0xe15d5b16,
    0x007f3e86, 0x37088980, 0xa507ea32, 0x6fab9537, 0x17406110, 0x0d8cd6f1, 0xcdaa3b6d, 0xc0bbbe37,
    0x83613bda, 0xdb48a363, 0x0b02e931, 0x6fd15ca7, 0x521afaca, 0x31338431, 0x6ed41a95, 0x6d437890,
    0xc39c91f2, 0x9eccabbd, 0xb5c9a0e6, 0x532fb63c, 0xd2c741c6, 0x07237ea3, 0xa4954b68, 0x4c191d76,
];

/// Has the functions of this crate.
pub struct Sha256;

impl<W: Word> Compression<W> for Sha256 {
    #[inline(always)]
    fn big_sigma0(x: W) -> W {
        x.turn(2).differ(x.turn(13)).differ(x.turn(22))
    }

    #[inline(always)]
    fn big_sigma1(x: W) -> W {
        x.turn(6).differ(x.turn(11)).differ(x.turn(25))
    }

    #[inline(always)]
    fn small_sigma0(x: W) -> W {
        x.turn(7).differ(x.turn(18)).differ(x.shift(3))
    }

    #[inline(always)]
    fn small_sigma1(x: W) -> W {
        x.turn(17).differ(x.turn(19)).differ(x.shift(10))
    }

    #[inline(always)]
    fn schedule(words: &[W; 16]) -> [W; 64] {
        let mut w = [W::all(0); 64];
        let mut i = 0;
        while i < 16 {
            w[i] = words[i];
            i += 1;
        }
        while i < 64 {
            let near = <Sha256 as Compression<W>>::small_sigma1(w[i - 2]).plus(w[i - 7]);
            let far = <Sha256 as Compression<W>>::small_sigma0(w[i - 15]);
            w[i] = near.plus(far).plus(w[i - 16]);
            i += 1;
        }
        i = 0;
        while i < 64 {
            w[i] = w[i].plus(W::all(K[i]));
            i += 1;
        }
        w
    }

    #[inline(always)]
    fn round(vars: (W, W, W, W), more: (W, W, W, W), w: W) -> (W, W) {
        let (a, b, c, d) = vars;
        let (e, f, g, h) = more;
        let t = h
            .plus(<Sha256 as Compression<W>>::big_sigma1(e))
            .plus(e.choose(f, g))
            .plus(w);
        let s = <Sha256 as Compression<W>>::big_sigma0(a).plus(a.most(b, c));
        (d.plus(t), t.plus(s))
    }

    /// Each pass of the loop does eight rounds, after which the eight variables are back in their places, so
    /// nothing has to be moved.
    #[inline(always)]
    fn compress(state: &mut [W; 8], w: &[W; 64]) {
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        let mut i = 0;
        while i < 64 {
            (d, h) = Sha256::round((a, b, c, d), (e, f, g, h), w[i]);
            (c, g) = Sha256::round((h, a, b, c), (d, e, f, g), w[i + 1]);
            (b, f) = Sha256::round((g, h, a, b), (c, d, e, f), w[i + 2]);
            (a, e) = Sha256::round((f, g, h, a), (b, c, d, e), w[i + 3]);
            (h, d) = Sha256::round((e, f, g, h), (a, b, c, d), w[i + 4]);
            (g, c) = Sha256::round((d, e, f, g), (h, a, b, c), w[i + 5]);
            (f, b) = Sha256::round((c, d, e, f), (g, h, a, b), w[i + 6]);
            (e, a) = Sha256::round((b, c, d, e), (f, g, h, a), w[i + 7]);
            i += 8;
        }
        *state = [
            a.plus(state[0]),
            b.plus(state[1]),
            c.plus(state[2]),
            d.plus(state[3]),
            e.plus(state[4]),
            f.plus(state[5]),
            g.plus(state[6]),
            h.plus(state[7]),
        ];
    }
}
