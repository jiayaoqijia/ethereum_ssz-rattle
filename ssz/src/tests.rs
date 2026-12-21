// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The crate's small tests. They are apart from the code, because all of that is proved
// never to panic, and a test that fails has to.

use crate::merkle::{
    MAX_DEPTH, Root, ZERO_ROOT, depth_for, merkle_root, merkleize, merkleize_progressive, mix_in_selector, number_chunk,
    root_at_depth, zero_root,
};
use crate::bits::{BitList, BitVector};
use crate::proof::{branch_of, root_from_branch, root_from_padded_branch};
use crate::tree::{Form, Tree, binary};
use sha256::sha256_pair;

#[test]
fn the_table_of_zero_roots_is_right() {
    let mut root = ZERO_ROOT;
    for depth in 0..=MAX_DEPTH {
        assert_eq!(zero_root(depth), root);
        root = sha256_pair(&root, &root);
    }
}

/// The definition, without any short cut.
fn plain(chunks: &[Root], depth: usize) -> Root {
    if depth == 0 {
        return if chunks.is_empty() {
            ZERO_ROOT
        } else {
            chunks[0]
        };
    }
    let half = chunks.len().min(1 << (depth - 1));
    sha256_pair(
        &plain(&chunks[..half], depth - 1),
        &plain(&chunks[half..], depth - 1),
    )
}

#[test]
fn roots_follow_the_definition() {
    let chunks: Vec<Root> = (0..40).map(|i| number_chunk(i * i + 1)).collect();
    for n in 0..chunks.len() {
        for depth in depth_for(n as u64)..8 {
            assert_eq!(
                root_at_depth(&chunks[..n], depth),
                plain(&chunks[..n], depth)
            );
        }
    }
}

#[test]
fn updates_agree_with_roots_from_scratch() {
    for form in [binary(128), Form::Progressive] {
        let mut tree = Tree::new(form);
        let mut chunks: Vec<Root> = Vec::new();
        let mut random = 1u64;
        for step in 0..400u64 {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(step);
            let count = (random >> 33) as usize % 101;
            let mut changes = Vec::new();
            for i in 0..count {
                if i >= chunks.len() || (random >> (i % 60)) % 7 == 0 {
                    changes.push((i, number_chunk(random ^ i as u64)));
                }
            }
            chunks.resize(count, ZERO_ROOT);
            for (i, chunk) in &changes {
                chunks[*i] = *chunk;
            }
            tree.update(count, &changes);
            let expected = match form {
                Form::Binary(_) => merkleize(&chunks, 128),
                Form::Progressive => merkleize_progressive(&chunks),
            };
            assert_eq!(tree.root(), expected, "step {step}");
        }
    }
}

#[test]
fn the_other_roots_agree() {
    let bytes: Vec<u8> = (0..100).collect();
    assert_eq!(merkle_root(&bytes, 0), root_at_depth(&crate::merkle::chunks_of(&bytes), 2));
    assert_eq!(merkle_root(&bytes, 5), root_at_depth(&crate::merkle::chunks_of(&bytes), 3));
    let root = number_chunk(5);
    assert_eq!(mix_in_selector(&root, 3), Some(sha256_pair(&root, &number_chunk(3))));
    assert_eq!(mix_in_selector(&root, 128), None);
}

#[test]
fn single_bits_agree_with_a_row_of_booleans() {
    let mut row: Vec<bool> = (0..13).map(|i| i % 3 == 0).collect();
    let mut list = BitList::<20>::new(&row).unwrap();
    let mut vector = BitVector::<13>::new(&row).unwrap();
    for i in [0, 7, 8, 12, 5, 12] {
        row[i] = !row[i];
        list.set(i, row[i]).unwrap();
        vector.set(i, row[i]).unwrap();
        assert_eq!(list, BitList::new(&row).unwrap());
        for j in 0..13 {
            assert_eq!(list.get(j), Some(row[j]));
            assert_eq!(vector.get(j), Some(row[j]));
        }
    }
    assert_eq!((list.get(13), vector.get(13)), (None, None));
    assert!(list.set(13, true).is_err() && vector.set(13, true).is_err());
    assert!(BitList::<12>::new(&row).is_err() && BitVector::<14>::new(&row).is_err());
}

#[test]
fn a_padded_branch_gives_the_same_root() {
    let leaves: Vec<Root> = (0..5).map(number_chunk).collect();
    let branch = branch_of(&leaves, 3, 4);
    let mut padded = vec![ZERO_ROOT; 2];
    padded.extend_from_slice(&branch);
    let root = Some(root_at_depth(&leaves, 3));
    assert_eq!(root_from_branch(&leaves[4], &branch, 12), root);
    assert_eq!(root_from_padded_branch(&leaves[4], &padded, 12), root);
    padded[0] = number_chunk(1);
    assert_eq!(root_from_padded_branch(&leaves[4], &padded, 12), None);
}
