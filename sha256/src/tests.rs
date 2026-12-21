// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The hashes here are those of Python's `hashlib`.

use crate::{Hashing, Sha256, sha256_level, sha256_pair, sha256_pairs};

fn node(i: usize) -> [u8; 32] {
    std::array::from_fn(|k| (i * 31 + k * 7 + 3) as u8)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

const HASHES: [&str; 9] = [
    "5e38a26510fd5e1062cbfc0383c0f04ad40c87f1777fd626f99a0138eb354133",
    "d9d310acf0189206b98365672088b2b4d4dc2af630b48e770deee33ae243f5dc",
    "5c7016cf14d4daf61f9e090e7d7db0411b0ef617dbe7e7c5d48a509e1d30007b",
    "923a8139616c9a1c8412becebfc02a0e5b5cff060685e8d21b5111940cf96997",
    "fef5ca80004fd7246a0dc9abcd27e057685d0ede3eacb7eacd0d82703d3a3ad1",
    "a3e63535beec8c0f06846723cc3efb4e49a47f7248877b85a6635378c22f15b1",
    "e7d8339dd5d2597cf208782a4904cb43094ae65bfc2ca770437f427f10b76a2f",
    "2b0964455505ecfc271bb820708ee763d8e8af4d10c0f3c5563eb20971ccf9d1",
    "39a17e6f78fb447ee113626cd4105f40fc133158d5892985adf164bbdbe7c2b9",
];

#[test]
fn single_pairs() {
    for (i, hash) in HASHES.iter().enumerate() {
        assert_eq!(hex(&sha256_pair(&node(2 * i), &node(2 * i + 1))), *hash);
    }
}

#[test]
fn eight_pairs() {
    let nodes = std::array::from_fn(node);
    for (hash, expected) in sha256_pairs(&nodes).iter().zip(HASHES) {
        assert_eq!(hex(hash), expected);
    }
    assert_eq!(Sha256::pairs(&nodes), sha256_pairs(&nodes));
}

#[test]
fn levels_are_hashed_like_single_pairs() {
    let nodes: Vec<_> = (0..75).map(node).collect();
    let spare = node(99);
    for count in [0, 1, 2, 15, 16, 17, 32, 33, 75] {
        let mut above = Vec::new();
        sha256_level(&nodes[..count], &spare, &mut above);
        assert_eq!(above.len(), count.div_ceil(2));
        for (i, parent) in above.iter().enumerate() {
            let right = nodes[..count].get(2 * i + 1).unwrap_or(&spare);
            assert_eq!(*parent, sha256_pair(&nodes[2 * i], right));
        }
    }
}
