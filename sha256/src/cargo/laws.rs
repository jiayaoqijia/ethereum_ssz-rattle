// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The traits of `laws.rt` for Cargo, without their clauses. A trait that only says what a value means is empty here,
// and every type has it.

use crate::words::Lanes;

/// What the lanes of a value hold.
pub trait Side {}

impl<T: ?Sized> Side for T {}

/// A 32-bit word, or several side by side.
pub trait Word: Side + Copy {
    fn all(value: u32) -> Self;

    fn plus(self, other: Self) -> Self;

    fn differ(self, other: Self) -> Self;

    /// The bits of `b` where `self` has a one, and of `c` elsewhere.
    fn choose(self, b: Self, c: Self) -> Self;

    /// The bits that two of the three have.
    fn most(self, b: Self, c: Self) -> Self;

    /// Shifts to the right.
    fn shift(self, by: u32) -> Self;

    /// Turns to the right.
    fn turn(self, by: u32) -> Self;
}

/// The compression function, for each lane.
pub trait Compression<W: Word> {
    fn big_sigma0(x: W) -> W;

    fn big_sigma1(x: W) -> W;

    fn small_sigma0(x: W) -> W;

    fn small_sigma1(x: W) -> W;

    /// The message schedule with the round constants added, from the 16 words of a block.
    fn schedule(words: &[W; 16]) -> [W; 64];

    /// One round. Of the eight variables, only the new values of `d` and `h` aren't just moved.
    fn round(vars: (W, W, W, W), more: (W, W, W, W), w: W) -> (W, W);

    /// The next hash value, from a schedule with the constants added.
    fn compress(state: &mut [W; 8], w: &[W; 64]);
}

/// Between bytes and words.
pub trait Digests {
    /// Word `i` of a node.
    fn word(node: &[u8; 32], i: usize) -> u32;

    fn digest(state: &[u32; 8]) -> [u8; 32];

    /// Word `i` of each of eight pairs of nodes.
    fn load(nodes: &[[u8; 32]; 16], i: usize) -> Lanes;

    /// The same words in every lane.
    fn spread<const N: usize>(words: &[u32; N]) -> [Lanes; N];

    /// The digest in each lane.
    fn unload(state: &[Lanes; 8]) -> [[u8; 32]; 8];
}

/// What this crate is for.
pub trait Hashing {
    /// The hash of two nodes of a tree, one after the other.
    fn pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32];

    /// The hashes of eight pairs: of the first two nodes, the next two, and so on.
    fn pairs(nodes: &[[u8; 32]; 16]) -> [[u8; 32]; 8];

    /// Adds the parents of a tree's level to `above`. If the level has an odd number of nodes, `spare` is the
    /// last one's sibling.
    fn level(below: &[[u8; 32]], spare: &[u8; 32], above: &mut Vec<[u8; 32]>);
}
