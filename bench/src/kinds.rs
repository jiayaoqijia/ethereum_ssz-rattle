// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

pub use crate::containers::FixedTestStruct;
pub use ssz::{Decode, Encode, TreeHash};
use ssz::VariableList;

pub type Numbers = VariableList<u64, 16384>;
pub type Hashes = VariableList<[u8; 32], 8192>;
pub type List = VariableList<u64, 128>;
pub type Lists = VariableList<List, 1024>;
pub type Containers = VariableList<FixedTestStruct, 1024>;
