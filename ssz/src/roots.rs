// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The roots of values.

use crate::bits::{BitList, BitVector};
use crate::bounded::{FixedVector, VariableList};
use crate::laws::{Encode, ItemLaws, MerkleLaws, TreeHash};
use crate::merkle::{Merkle, Root};

impl TreeHash for u8 {
    fn is_basic() -> bool {
        true
    }

    fn tree_hash_packing_factor() -> usize {
        32
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::number_chunk(*self as u64)
    }
}

impl TreeHash for u16 {
    fn is_basic() -> bool {
        true
    }

    fn tree_hash_packing_factor() -> usize {
        16
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::number_chunk(*self as u64)
    }
}

impl TreeHash for u32 {
    fn is_basic() -> bool {
        true
    }

    fn tree_hash_packing_factor() -> usize {
        8
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::number_chunk(*self as u64)
    }
}

impl TreeHash for u64 {
    fn is_basic() -> bool {
        true
    }

    fn tree_hash_packing_factor() -> usize {
        4
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::number_chunk(*self)
    }
}

impl TreeHash for u128 {
    fn is_basic() -> bool {
        true
    }

    fn tree_hash_packing_factor() -> usize {
        2
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::bytes_root(&self.to_le_bytes(), 1)
    }
}

impl TreeHash for bool {
    fn is_basic() -> bool {
        true
    }

    fn tree_hash_packing_factor() -> usize {
        32
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::number_chunk(if *self { 1 } else { 0 })
    }
}

impl<const N: usize> TreeHash for [u8; N] {
    fn is_basic() -> bool {
        false
    }

    fn tree_hash_packing_factor() -> usize {
        1
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::bytes_root(self.as_slice(), N.div_ceil(32) as u64)
    }
}

impl<const N: usize> TreeHash for BitVector<N> {
    fn is_basic() -> bool {
        false
    }

    fn tree_hash_packing_factor() -> usize {
        1
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::bytes_root(&self.bytes, N.div_ceil(256) as u64)
    }
}

impl<const N: usize> TreeHash for BitList<N> {
    fn is_basic() -> bool {
        false
    }

    fn tree_hash_packing_factor() -> usize {
        1
    }

    fn tree_hash_root(&self) -> Root {
        let body = Merkle::bytes_root(&self.bytes, N.div_ceil(256) as u64);
        Merkle::mix_in_length(&body, self.count as u64)
    }
}

impl<T: TreeHash, const N: usize> TreeHash for VariableList<T, N> {
    fn is_basic() -> bool {
        false
    }

    fn tree_hash_packing_factor() -> usize {
        1
    }

    fn tree_hash_root(&self) -> Root {
        let body = Merkle::items_root(&self.items, N);
        Merkle::mix_in_length(&body, self.items.len() as u64)
    }
}

impl<T: TreeHash, const N: usize> TreeHash for FixedVector<T, N> {
    fn is_basic() -> bool {
        false
    }

    fn tree_hash_packing_factor() -> usize {
        1
    }

    fn tree_hash_root(&self) -> Root {
        Merkle::items_root(&self.items, N)
    }
}

impl<T: TreeHash> ItemLaws<T> for Merkle {
    fn items_root(items: &Vec<T>, count: usize) -> Root {
        if T::is_basic() {
            let per_chunk = T::tree_hash_packing_factor();
            let limit = if per_chunk == 0 { 0 } else { count.div_ceil(per_chunk) };
            return Merkle::bytes_root(&items.as_ssz_bytes(), limit as u64);
        }
        let mut roots = Vec::with_capacity(items.len());
        for item in items {
            roots.push(item.tree_hash_root());
        }
        Merkle::merkleize(&roots, count as u64)
    }
}
