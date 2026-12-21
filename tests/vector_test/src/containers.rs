// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The containers of the ssz_generic vectors. They claim nothing with `Meaning`, so here all of this is only tested.

use ssz::{
    AddField, BitList, BitVector, Decode, Encode, Fault, FindFields, FixedVector, Meaning, Root, Rooted, SszDecoderBuilder,
    SszEncoder, TreeHash, VariableList, WriteFields, container_root,
};

macro_rules! container {
    ($name:ident { $($field:ident: $kind:ty),* $(,)? }) => {
        #[derive(Clone, PartialEq, Debug)]
        pub struct $name {
            $(pub $field: $kind),*
        }

        impl Meaning for $name {}

        impl Rooted for $name {}

        impl Encode for $name {
            fn is_ssz_fixed_len() -> bool {
                true $(&& <$kind as Encode>::is_ssz_fixed_len())*
            }

            fn ssz_fixed_len() -> usize {
                if <$name as Encode>::is_ssz_fixed_len() { front_of(&[$(<$kind as Encode>::ssz_fixed_len()),*]) } else { 4 }
            }

            fn ssz_bytes_len(&self) -> usize {
                let front = front_of(&[$(<$kind as Encode>::ssz_fixed_len()),*]);
                front_of(&[front, $(if <$kind as Encode>::is_ssz_fixed_len() { 0 } else { self.$field.ssz_bytes_len() }),*])
            }

            fn ssz_append(&self, buf: &mut Vec<u8>) {
                let mut encoder = SszEncoder::container(buf, front_of(&[$(<$kind as Encode>::ssz_fixed_len()),*]));
                $(encoder.append(&self.$field);)*
                encoder.finalize();
            }
        }

        impl Decode for $name {
            fn is_ssz_fixed_len() -> bool {
                <$name as Encode>::is_ssz_fixed_len()
            }

            fn ssz_fixed_len() -> usize {
                <$name as Encode>::ssz_fixed_len()
            }

            fn from_ssz_bytes(bytes: &[u8]) -> Result<$name, Fault> {
                let mut builder = SszDecoderBuilder::new(bytes);
                $(builder.register_type::<$kind>()?;)*
                let mut decoder = builder.build()?;
                Ok($name { $($field: decoder.decode_next::<$kind>()?),* })
            }
        }

        impl TreeHash for $name {
            fn is_basic() -> bool {
                false
            }

            fn tree_hash_packing_factor() -> usize {
                1
            }

            fn tree_hash_root(&self) -> Root {
                container_root(&[$(self.$field.tree_hash_root()),*])
            }
        }
    };
}

/// The sum of some sizes.
fn front_of(sizes: &[usize]) -> usize {
    let mut sum: usize = 0;
    for &size in sizes {
        sum = sum.saturating_add(size);
    }
    sum
}

container!(SingleFieldTestStruct { a: u8 });
container!(SmallTestStruct { a: u16, b: u16 });
container!(FixedTestStruct { a: u8, b: u64, c: u32 });
container!(VarTestStruct { a: u16, b: VariableList<u16, 1024>, c: u8 });
container!(ComplexTestStruct {
    a: u16,
    b: VariableList<u16, 128>,
    c: u8,
    d: VariableList<u8, 256>,
    e: VarTestStruct,
    f: FixedVector<FixedTestStruct, 4>,
    g: FixedVector<VarTestStruct, 2>,
});
container!(BitsStruct {
    a: BitList<5>,
    b: BitVector<2>,
    c: BitVector<1>,
    d: BitList<6>,
    e: BitVector<8>,
});
