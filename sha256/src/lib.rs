// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! SHA-256 of pairs of 32-byte nodes, one pair or eight at once. This is the root that Cargo builds from.

mod compress;
#[cfg(not(feature = "simd"))]
mod lanes;
#[path = "cargo/laws.rs"]
mod laws;
mod nodes;
mod words;

pub use compress::Sha256;
pub use laws::{Compression, Digests, Hashing, Side, Word};
pub use nodes::{sha256_level, sha256_pair, sha256_pairs};

#[cfg(test)]
mod tests;
