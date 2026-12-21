// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod kinds {
    pub use ssz::{Decode, Encode};
    use ssz_derive::{Decode, Encode};
    use ssz_types::VariableList;
    use ssz_types::typenum::{U1024, U128, U16384, U8192};
    pub use tree_hash::TreeHash;
    use tree_hash_derive::TreeHash;

    #[derive(Clone, Debug, PartialEq, Encode, Decode, TreeHash)]
    pub struct FixedTestStruct {
        pub a: u8,
        pub b: u64,
        pub c: u32,
    }

    pub type Numbers = VariableList<u64, U16384>;
    pub type Hashes = VariableList<[u8; 32], U8192>;
    pub type List = VariableList<u64, U128>;
    pub type Lists = VariableList<List, U1024>;
    pub type Containers = VariableList<FixedTestStruct, U1024>;
}
#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
