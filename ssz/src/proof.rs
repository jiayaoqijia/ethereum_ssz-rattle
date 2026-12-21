// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Generalized indices and Merkle proofs. `laws.rt` has the contracts of the methods here. The functions below
// them only pass on to these.
//
// The root has index 1, and the children of node n have 2n and 2n + 1.

use crate::laws::{BranchLaws, MerkleLaws};
use crate::merkle::{Merkle, Root, close_spine};
use sha256::{Hashing, Sha256};

impl BranchLaws for Merkle {
    fn same(one: &Root, other: &Root) -> bool {
        let mut i = 0;
        while i < 32 {
            if one[i] != other[i] {
                return false;
            }
            i += 1;
        }
        true
    }

    fn depth_of(index: u128) -> usize {
        if index == 0 {
            0
        } else {
            127 - index.leading_zeros() as usize
        }
    }

    fn climb(leaf: &Root, branch: &[Root], index: u128) -> Root {
        let mut node = *leaf;
        let mut at = index;
        for sibling in branch {
            node = if at % 2 == 1 {
                Sha256::pair(sibling, &node)
            } else {
                Sha256::pair(&node, sibling)
            };
            at /= 2;
        }
        node
    }

    fn root_from_branch(leaf: &Root, branch: &[Root], index: u128) -> Option<Root> {
        if index == 0 || branch.len() != Merkle::depth_of(index) {
            return None;
        }
        Some(Merkle::climb(leaf, branch, index))
    }

    fn is_valid_branch(leaf: &Root, branch: &[Root], depth: usize, position: u64, root: &Root) -> bool {
        if branch.len() != depth {
            return false;
        }
        Merkle::same(&Merkle::climb(leaf, branch, position as u128), root)
    }

    fn subtree(leaves: &[Root], i: usize, depth: usize) -> Root {
        if depth >= 64 {
            return Merkle::root_at_depth(if i == 0 { leaves } else { &[] }, depth);
        }
        let width = 1usize << depth;
        if i > leaves.len() >> depth {
            return Merkle::root_at_depth(&[], depth);
        }
        let start = i * width;
        let rest = &leaves[start..];
        Merkle::root_at_depth(if rest.len() < width { rest } else { &rest[..width] }, depth)
    }

    fn branch_of(leaves: &[Root], depth: usize, position: usize) -> Vec<Root> {
        let mut branch = Vec::new();
        let mut height = 0;
        let mut at = position;
        while height < depth && height < 64 {
            let sibling = if at % 2 == 1 { at - 1 } else { at + 1 };
            branch.push(Merkle::subtree(leaves, sibling, height));
            at /= 2;
            height += 1;
        }
        branch
    }
}

/// How far below the root an index lies.
pub fn depth_of(index: u128) -> usize {
    Merkle::depth_of(index)
}

/// The index of node `inner` of the subtree at node `outer`, if it fits.
pub fn join(outer: u128, inner: u128) -> Option<u128> {
    let depth = depth_of(inner);
    if inner == 0 || depth > 126 || depth_of(outer) > 126 - depth {
        return None;
    }
    Some(outer << depth | (inner ^ (1 << depth)))
}

/// The root of a tree that has `leaf` at an index, with these siblings from
/// the leaf upward. The branch has to be as long as the index is deep.
pub fn root_from_branch(leaf: &Root, branch: &[Root], index: u128) -> Option<Root> {
    Merkle::root_from_branch(leaf, branch, index)
}

/// The same as `root_from_branch`, if zeros were put before a branch to fill it
/// up.
pub fn root_from_padded_branch(leaf: &Root, branch: &[Root], index: u128) -> Option<Root> {
    let extra = branch.len().checked_sub(depth_of(index))?;
    let mut i = 0;
    while i < extra {
        if branch[i] != [0; 32] {
            return None;
        }
        i += 1;
    }
    root_from_branch(leaf, &branch[extra..], index)
}

/// Whether `leaf` is at place `position` of the row that lies `depth` below the root.
pub fn is_valid_branch(leaf: &Root, branch: &[Root], depth: usize, position: u64, root: &Root) -> bool {
    Merkle::is_valid_branch(leaf, branch, depth, position, root)
}

/// The siblings on the way up from one leaf of a tree of the given depth.
pub fn branch_of(leaves: &[Root], depth: usize, position: usize) -> Vec<Root> {
    Merkle::branch_of(leaves, depth, position)
}

/// The same in a progressive tree.
pub fn branch_in_progressive(leaves: &[Root], position: usize) -> Vec<Root> {
    // The subtrees before the leaf's own are left siblings of the spine.
    let mut before = Vec::new();
    let mut start = 0;
    let mut depth = 0;
    while depth < 62 && position - start >= 1 << depth {
        before.push(Merkle::subtree(&leaves[start.min(leaves.len())..], 0, depth));
        start += 1 << depth;
        depth += 2;
    }
    let rest = &leaves[start.min(leaves.len())..];
    let width = (1usize << depth).min(rest.len());
    let mut branch = branch_of(&rest[..width], depth, position - start);
    branch.push(progressive_from(&rest[width..], depth + 2));
    while let Some(sibling) = before.pop() {
        branch.push(sibling);
    }
    branch
}

/// What is left of a progressive tree from a subtree of some depth on.
fn progressive_from(leaves: &[Root], depth: usize) -> Root {
    let mut roots = Vec::new();
    let mut start = 0;
    let mut depth = depth;
    while start < leaves.len() && depth < 62 {
        roots.push(Merkle::subtree(&leaves[start..], 0, depth));
        start = start.saturating_add(1 << depth);
        depth += 2;
    }
    close_spine(&roots)
}

/// The index of a leaf of a progressive tree.
pub fn progressive_index(position: u64) -> u128 {
    let mut rest = position;
    let mut spine = 2u128;
    let mut depth = 0u32;
    while depth < 62 && rest >= 1 << depth {
        rest -= 1 << depth;
        spine = spine << 1 | 2;
        depth += 2;
    }
    // Each level's subtree is the left child of a node of the spine.
    spine << depth | rest as u128
}
