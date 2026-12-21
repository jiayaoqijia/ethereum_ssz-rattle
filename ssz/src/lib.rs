// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Ethereum's Simple Serialize (SSZ): encoding, decoding, Merkle roots and Merkle proofs. This is the root that Cargo
//! builds from.

mod basic;
mod bits;
mod bounded;
mod containers;
mod fault;
#[path = "cargo/laws.rs"]
mod laws;
mod lists;
pub mod merkle;
mod offsets;
pub mod parts;
pub mod proof;
mod roots;
pub mod tree;

pub use containers::{SszDecoder, SszDecoderBuilder, SszEncoder};
pub use bounded::{FixedVector, VariableList};
pub use bits::{BitList, BitVector, Bits, check_bit_vector, read_bit_list, write_bit_list};
pub use fault::Fault;
pub use laws::{
    BitLaws, BranchLaws, ItemLaws, MerkleLaws, Rooted, TreeHash,
    AddField, AddKind, Decode, Encode, Fields, FindFields, Kinds, Left, Meaning, NextField, OffsetLaws, Table, TableLaws,
    WriteFields,
};
pub use merkle::{
    Merkle, Root, ZERO_ROOT, bytes_root, container_root, merkle_root, merkleize, merkleize_progressive, mix_in_length,
    mix_in_selector, next_power_of_two,
};
pub use offsets::{OFFSET, Offsets, Reader, list_count, list_offsets, split_offset, vector_offsets};
pub use proof::{branch_of, is_valid_branch};
pub use tree::Tree;

#[cfg(test)]
mod tests;
