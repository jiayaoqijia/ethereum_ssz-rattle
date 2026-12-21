// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// SHA-256 of the 64-byte inputs that hash trees are made of.

use crate::compress::{PADDING, START, Sha256};
use crate::laws::{Compression, Digests, Hashing};
use crate::words::Lanes;

impl Digests for Sha256 {
    #[inline(always)]
    fn word(node: &[u8; 32], i: usize) -> u32 {
        let at = 4 * i;
        u32::from_be_bytes([node[at], node[at + 1], node[at + 2], node[at + 3]])
    }

    #[inline(always)]
    fn digest(state: &[u32; 8]) -> [u8; 32] {
        let mut out = [0u8; 32];
        let mut i = 0;
        while i < 8 {
            let bytes = state[i].to_be_bytes();
            out[4 * i] = bytes[0];
            out[4 * i + 1] = bytes[1];
            out[4 * i + 2] = bytes[2];
            out[4 * i + 3] = bytes[3];
            i += 1;
        }
        out
    }

    #[inline(always)]
    fn load(nodes: &[[u8; 32]; 16], i: usize) -> Lanes {
        let mut words = [0u32; 8];
        let mut pair = 0;
        while pair < 8 {
            // A pair's word `i` is in its left node, or in its right one from 8 on.
            words[pair] = Sha256::word(&nodes[2 * pair + i / 8], i % 8);
            pair += 1;
        }
        Lanes::from_array(words)
    }

    #[inline(always)]
    fn spread<const N: usize>(words: &[u32; N]) -> [Lanes; N] {
        let mut out = [Lanes::splat(0); N];
        let mut i = 0;
        while i < N {
            out[i] = Lanes::splat(words[i]);
            i += 1;
        }
        out
    }

    #[inline(always)]
    fn unload(state: &[Lanes; 8]) -> [[u8; 32]; 8] {
        let mut words = [[0u32; 8]; 8];
        let mut i = 0;
        while i < 8 {
            words[i] = state[i].to_array();
            i += 1;
        }
        let mut out = [[0u8; 32]; 8];
        let mut k = 0;
        while k < 8 {
            out[k] = Sha256::digest(&[
                words[0][k], words[1][k], words[2][k], words[3][k], words[4][k], words[5][k], words[6][k],
                words[7][k],
            ]);
            k += 1;
        }
        out
    }
}

impl Hashing for Sha256 {
    fn pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        let mut words = [0u32; 16];
        let mut i = 0;
        while i < 8 {
            words[i] = Sha256::word(left, i);
            words[8 + i] = Sha256::word(right, i);
            i += 1;
        }
        let mut state = START;
        Sha256::compress(&mut state, &Sha256::schedule(&words));
        Sha256::compress(&mut state, &PADDING);
        Sha256::digest(&state)
    }

    fn pairs(nodes: &[[u8; 32]; 16]) -> [[u8; 32]; 8] {
        let mut words = [Lanes::splat(0); 16];
        let mut i = 0;
        while i < 16 {
            words[i] = Sha256::load(nodes, i);
            i += 1;
        }
        let mut state = Sha256::spread(&START);
        Sha256::compress(&mut state, &Sha256::schedule(&words));
        Sha256::compress(&mut state, &Sha256::spread(&PADDING));
        Sha256::unload(&state)
    }

    fn level(below: &[[u8; 32]], spare: &[u8; 32], above: &mut Vec<[u8; 32]>) {
        let mut rest = below;
        while let Some((nodes, after)) = rest.split_first_chunk::<16>() {
            above.extend_from_slice(&Sha256::pairs(nodes));
            rest = after;
        }
        while let Some((nodes, after)) = rest.split_first_chunk::<2>() {
            above.push(Sha256::pair(&nodes[0], &nodes[1]));
            rest = after;
        }
        if let Some(last) = rest.first() {
            above.push(Sha256::pair(last, spare));
        }
    }
}

/// The hash of two nodes of a tree, one after the other.
pub fn sha256_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    Sha256::pair(left, right)
}

/// The hashes of eight pairs: of the first two nodes, the next two, and so on.
pub fn sha256_pairs(nodes: &[[u8; 32]; 16]) -> [[u8; 32]; 8] {
    Sha256::pairs(nodes)
}

/// Adds the parents of a tree's level to `above`. If the level has an odd number of
/// nodes, `spare` is the last one's sibling.
pub fn sha256_level(below: &[[u8; 32]], spare: &[u8; 32], above: &mut Vec<[u8; 32]>) {
    Sha256::level(below, spare, above)
}
