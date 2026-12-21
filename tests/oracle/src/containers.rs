// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The containers of the ssz_generic vectors.

use crate::{Random, Sample};
use ssz_derive::{Decode, Encode};
use ssz_types::typenum::*;
use ssz_types::{BitList, BitVector, FixedVector, VariableList};
use tree_hash_derive::TreeHash;

macro_rules! container {
    ($(#[$more:meta])* $name:ident { $($field:ident: $kind:ty),* $(,)? }) => {
        #[derive(Clone, Debug, PartialEq, Encode, Decode, TreeHash)]
        $(#[$more])*
        pub struct $name {
            $(pub $field: $kind),*
        }

        impl Sample for $name {
            fn sample(random: &mut Random) -> $name {
                $name { $($field: Sample::sample(random)),* }
            }
        }
    };
}

container!(SingleFieldTestStruct { a: u8 });
container!(SmallTestStruct { a: u16, b: u16 });
container!(#[derive(Default)] FixedTestStruct { a: u8, b: u64, c: u32 });
container!(#[derive(Default)] VarTestStruct { a: u16, b: VariableList<u16, U1024>, c: u8 });
container!(ComplexTestStruct {
    a: u16,
    b: VariableList<u16, U128>,
    c: u8,
    d: VariableList<u8, U256>,
    e: VarTestStruct,
    f: FixedVector<FixedTestStruct, U4>,
    g: FixedVector<VarTestStruct, U2>,
});
container!(BitsStruct {
    a: BitList<U5>,
    b: BitVector<U2>,
    c: BitVector<U1>,
    d: BitList<U6>,
    e: BitVector<U8>,
});
