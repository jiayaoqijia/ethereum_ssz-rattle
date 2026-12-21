// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Roots of lists of 32-byte chunks. `laws.rt` has the contracts of the methods here. The functions below them
// only pass on to these.

use crate::laws::MerkleLaws;
use sha256::{Hashing, Sha256, sha256_pair};

mod zeros;

pub type Root = [u8; 32];

pub const ZERO_ROOT: Root = [0; 32];

/// The depth of the deepest tree of zeros whose root is in the table.
pub const MAX_DEPTH: usize = 64;

/// Has the functions on hash trees that carry contracts.
pub struct Merkle;

impl MerkleLaws for Merkle {
    fn zero_root(depth: usize) -> Root {
        zeros::TABLE[if depth < MAX_DEPTH { depth } else { MAX_DEPTH }]
    }

    fn depth_for(n: u64) -> usize {
        let mut depth = 0;
        while depth < 64 && (1u64 << depth) < n {
            depth += 1;
        }
        depth
    }

    fn pad(root: Root, from: usize, to: usize) -> Root {
        let mut root = root;
        let mut height = from;
        while height < to {
            root = Sha256::pair(&root, &Merkle::zero_root(height));
            height += 1;
        }
        root
    }

    fn root_at_depth(chunks: &[Root], depth: usize) -> Root {
        if chunks.is_empty() {
            return Merkle::zero_root(depth);
        }
        if chunks.len() == 1 {
            return Merkle::pad(chunks[0], 0, depth);
        }
        let mut level = Vec::with_capacity(chunks.len() / 2 + 1);
        Sha256::level(chunks, &ZERO_ROOT, &mut level);
        let mut height = 1;
        while level.len() > 1 {
            let mut above = Vec::with_capacity(level.len() / 2 + 1);
            Sha256::level(&level, &Merkle::zero_root(height), &mut above);
            level = above;
            height += 1;
        }
        match level.first() {
            Some(root) => Merkle::pad(*root, height, depth),
            None => Merkle::zero_root(depth),
        }
    }

    fn merkleize(chunks: &[Root], limit: u64) -> Root {
        Merkle::root_at_depth(chunks, Merkle::depth_for(limit))
    }

    fn bytes_root(bytes: &[u8], limit: u64) -> Root {
        Merkle::merkleize(&Merkle::chunks_of(bytes), limit)
    }

    fn number_chunk(n: u64) -> Root {
        let [a, b, c, d, e, f, g, h] = n.to_le_bytes();
        [
            a, b, c, d, e, f, g, h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]
    }

    fn mix_in_length(root: &Root, length: u64) -> Root {
        Sha256::pair(root, &Merkle::number_chunk(length))
    }

    fn chunks_of(bytes: &[u8]) -> Vec<Root> {
        let mut chunks = Vec::with_capacity(bytes.len().div_ceil(32));
        let mut rest = bytes;
        while let Some((chunk, after)) = rest.split_first_chunk::<32>() {
            chunks.push(*chunk);
            rest = after;
        }
        if !rest.is_empty() {
            let mut last = ZERO_ROOT;
            last[..rest.len()].copy_from_slice(rest);
            chunks.push(last);
        }
        chunks
    }
}

/// The root of a tree of zeros. The table ends at `MAX_DEPTH`.
pub fn zero_root(depth: usize) -> Root {
    Merkle::zero_root(depth)
}

/// The least power of two that isn't below `n`. At most `2^63`.
pub fn next_power_of_two(n: u64) -> u64 {
    let mut power = 1;
    while power < n && power < 1 << 63 {
        power *= 2;
    }
    power
}

/// How deep a tree has to be for `n` leaves.
pub fn depth_for(n: u64) -> usize {
    Merkle::depth_for(n)
}

/// The root of a tree of the given depth, whose first leaves are `chunks` and the rest of it zero. The tree
/// needs room for all the chunks: with more of them, this gives the root of a deeper tree.
pub fn root_at_depth(chunks: &[Root], depth: usize) -> Root {
    Merkle::root_at_depth(chunks, depth)
}

/// Puts a tree of height `from` into the left corner of one of height `to`.
pub fn pad(root: Root, from: usize, to: usize) -> Root {
    Merkle::pad(root, from, to)
}

/// The root of bytes that are packed into chunks, for up to `limit` chunks.
pub fn bytes_root(bytes: &[u8], limit: u64) -> Root {
    Merkle::bytes_root(bytes, limit)
}

/// The root of a container, from the roots of its fields.
pub fn container_root(fields: &[Root]) -> Root {
    Merkle::merkleize(fields, fields.len() as u64)
}

/// The root of at most `limit` chunks.
pub fn merkleize(chunks: &[Root], limit: u64) -> Root {
    Merkle::merkleize(chunks, limit)
}

/// The root of EIP-7916's tree: subtrees of 1, 4, 16 and so on chunks hang off
/// a spine that a zero closes.
pub fn merkleize_progressive(chunks: &[Root]) -> Root {
    let mut roots = Vec::new();
    let mut rest = chunks;
    let mut depth = 0;
    while !rest.is_empty() && depth < 62 {
        let width = (1usize << depth).min(rest.len());
        roots.push(root_at_depth(&rest[..width], depth));
        rest = &rest[width..];
        depth += 2;
    }
    close_spine(&roots)
}

/// Joins the subtrees of a progressive tree, the smallest first.
pub fn close_spine(roots: &[Root]) -> Root {
    let mut root = ZERO_ROOT;
    let mut i = roots.len();
    while i > 0 {
        i -= 1;
        root = sha256_pair(&roots[i], &root);
    }
    root
}

/// A number as a little-endian chunk.
pub fn number_chunk(n: u64) -> Root {
    Merkle::number_chunk(n)
}

/// The root of a list, from the root of its elements and their number.
pub fn mix_in_length(root: &Root, length: u64) -> Root {
    Merkle::mix_in_length(root, length)
}

/// The root of a union, from the root of its value and its selector. Selectors above 127 are reserved.
pub fn mix_in_selector(root: &Root, selector: u8) -> Option<Root> {
    if selector > 127 {
        return None;
    }
    Some(Merkle::mix_in_length(root, selector as u64))
}

/// The root of bytes that are packed into chunks, in a tree for at least `minimum_leaf_count` of them.
pub fn merkle_root(bytes: &[u8], minimum_leaf_count: usize) -> Root {
    let chunks = bytes.len() / 32 + (bytes.len() % 32 != 0) as usize;
    Merkle::bytes_root(bytes, chunks.max(minimum_leaf_count) as u64)
}

/// Cuts bytes into chunks, the last one filled up with zeros.
pub fn chunks_of(bytes: &[u8]) -> Vec<Root> {
    Merkle::chunks_of(bytes)
}
