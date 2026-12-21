// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The traits of `laws.rt` for Cargo, without their clauses. A trait that only says what a value means is empty here,
// and every type has it.

use crate::containers::SszDecoder;
use crate::fault::Fault;
use crate::merkle::Root;
use crate::offsets::Offsets;

/// What the encoding of a type means. An impl may leave out all of it, and then nothing is claimed: neither
/// for the type, nor for a list of it.
pub trait Meaning {}

impl<T: ?Sized> Meaning for T {}

/// What the root of a type's values is. As with `Meaning`, an impl may leave this out, and then nothing is claimed.
pub trait Rooted: Meaning {}

impl<T: ?Sized> Rooted for T {}

/// Writes values. The names are those of the Rust crate `ethereum_ssz`.
pub trait Encode: Meaning {
    /// Whether all values of this type have the same size.
    fn is_ssz_fixed_len() -> bool;

    /// The size of a value of fixed size. Else the size of an offset, which is 4.
    fn ssz_fixed_len() -> usize;

    /// How many bytes `ssz_append` adds.
    fn ssz_bytes_len(&self) -> usize;

    /// Adds the encoding to `buf`. SSZ allows less than 2^32 bytes, since an offset has 32 bits.
    fn ssz_append(&self, buf: &mut Vec<u8>);

    /// The encoding by itself.
    fn as_ssz_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.ssz_bytes_len());
        self.ssz_append(&mut buf);
        buf
    }
}

/// Reads values.
pub trait Decode: Meaning + Sized {
    /// As in `Encode`.
    fn is_ssz_fixed_len() -> bool;

    /// As in `Encode`.
    fn ssz_fixed_len() -> usize;

    /// Reads one value from all of `bytes`.
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, Fault>;
}

/// Reading and writing offsets, in `offsets.rs`.
pub trait OffsetLaws {
    /// An offset's four bytes. Of a larger number, these are the lowest 32 bits.
    fn encode_length(len: usize) -> [u8; 4];

    /// The offset that the input starts with, and the rest.
    fn split_offset(bytes: &[u8]) -> Result<(usize, &[u8]), Fault>;

    /// The offsets of `count` elements of variable size. It refuses offsets that are out of order or point
    /// outside of the bodies, and accepts all others.
    fn vector_offsets(bytes: &[u8], count: usize) -> Result<Offsets<'_>, Fault>;

    /// The same for a list, whose first offset says how many elements there are.
    fn list_offsets(bytes: &[u8], limit: Option<u64>) -> Result<Offsets<'_>, Fault>;
}

/// What a table of offsets holds.
pub trait Table {}

impl<T: ?Sized> Table for T {}

/// Checking a table of offsets, and using it, in `offsets.rs`.
pub trait TableLaws<'a>: Table {
    /// Whether the bodies follow each other from `fixed` on, up to the end of the input.
    fn check(&self, fixed: usize) -> Result<(), Fault>;

    /// A body. After `check`, each one is there.
    fn body(&self, i: usize) -> Result<&'a [u8], Fault>;
}

/// What a container that is being written consists of.
pub trait Fields {}

impl<T: ?Sized> Fields for T {}

/// Writes a container field by field, in `containers.rs`.
pub trait WriteFields<'a>: Fields {
    /// Starts a container whose fields take `num_fixed_bytes`, with 4 for each one of variable size.
    fn container(buf: &'a mut Vec<u8>, num_fixed_bytes: usize) -> Self;

    /// Adds what waits for the end.
    fn finalize(self);
}

/// Adds a field of type `T`. Each such type has a trait of its own, since that is how a contract can speak of
/// `T`'s values.
pub trait AddField<T: Encode>: Fields {
    /// Adds the next field.
    fn append(&mut self, item: &T);
}

/// The types of the fields of a container that is to be read.
pub trait Kinds {}

impl<T: ?Sized> Kinds for T {}

/// The fields that are still to be read.
pub trait Left {}

impl<T: ?Sized> Left for T {}

/// Finds the fields of a container, in `containers.rs`.
pub trait FindFields<'a>: Kinds {
    fn new(bytes: &'a [u8]) -> Self;

    /// Checks all offsets, and cuts the input into its fields. It refuses just those inputs that aren't well
    /// formed.
    fn build(self) -> Result<SszDecoder<'a>, Fault>;
}

/// Names the type of a field that is to be found.
pub trait AddKind<T: Decode>: Kinds {
    /// The next field has type `T`.
    fn add_kind(&mut self);
}

/// Reads the next field, in `containers.rs`.
pub trait NextField<T: Decode>: Left {
    fn next_field(&mut self) -> Result<T, Fault>;
}

/// Packed bits, in `bits.rs`.
pub trait BitLaws {
    /// Whether these are the bytes of a bit vector: as many as `count` bits need, and zeros after the last bit.
    fn check_vector(bytes: &[u8], count: u64) -> Result<(), Fault>;

    /// Writes a bit list, given its bits, eight to a byte.
    fn write_list(row: &[u8], count: usize, out: &mut Vec<u8>);

    /// Reads a bit list, and gives its bits, eight to a byte, and their number.
    fn read_list(bytes: &[u8], limit: Option<u64>) -> Result<(Vec<u8>, usize), Fault>;
}

/// Hash trees, in `merkle.rs`.
pub trait MerkleLaws {
    /// The root of a tree of zeros.
    fn zero_root(depth: usize) -> Root;

    /// The depth of the least tree that has room for `n` leaves.
    fn depth_for(n: u64) -> usize;

    /// Puts a tree of height `from` into the left corner of one of height `to`.
    fn pad(root: Root, from: usize, to: usize) -> Root;

    /// The root of a tree of the given depth, whose first leaves are `chunks` and the rest of it zero.
    fn root_at_depth(chunks: &[Root], depth: usize) -> Root;

    /// `merkleize(chunks, limit)`.
    fn merkleize(chunks: &[Root], limit: u64) -> Root;

    /// `merkleize(pack(bytes), limit)`.
    fn bytes_root(bytes: &[u8], limit: u64) -> Root;

    /// `uint256(n)` as bytes.
    fn number_chunk(n: u64) -> Root;

    /// `mix_in_length(root, length)`.
    fn mix_in_length(root: &Root, length: u64) -> Root;

    /// `pack` of bytes.
    fn chunks_of(bytes: &[u8]) -> Vec<Root>;
}

/// Merkle proofs, in `proof.rs`.
pub trait BranchLaws {
    /// Whether two nodes are the same.
    fn same(one: &Root, other: &Root) -> bool;

    /// `floorlog2(index)`. Of 0, this is 0.
    fn depth_of(index: u128) -> usize;

    /// The root that a branch leads to. Bit `i` of the index says on which side the node is at height `i`.
    fn climb(leaf: &Root, branch: &[Root], index: u128) -> Root;

    /// `calculate_merkle_root(leaf, branch, index)`. It gives nothing exactly if the branch has another length
    /// than the index asks for.
    fn root_from_branch(leaf: &Root, branch: &[Root], index: u128) -> Option<Root>;

    /// `is_valid_merkle_branch(leaf, branch, depth, position, root)`, for a branch of `depth` nodes.
    fn is_valid_branch(leaf: &Root, branch: &[Root], depth: usize, position: u64, root: &Root) -> bool;

    /// The root of the `i`th subtree of the given depth.
    fn subtree(leaves: &[Root], i: usize, depth: usize) -> Root;

    /// The siblings on the way up from one leaf of a tree of the given depth.
    fn branch_of(leaves: &[Root], depth: usize, position: usize) -> Vec<Root>;
}

/// Gives the root of a value. The names are those of the Rust crate `tree_hash`.
pub trait TreeHash: Encode + Rooted {
    /// Whether a list packs these values into chunks. If not, it takes the root of each.
    fn is_basic() -> bool;

    /// How many values a chunk holds. Only a basic type needs this, and for others it is 1.
    fn tree_hash_packing_factor() -> usize;

    /// `hash_tree_root(value)`.
    fn tree_hash_root(&self) -> Root;
}

/// The root of some values of one type, in `roots.rs`.
pub trait ItemLaws<T: TreeHash> {
    /// The root of a vector of `count` elements, or that of a list for up to so many before its length is mixed in.
    fn items_root(items: &Vec<T>, count: usize) -> Root;
}
