// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reading and writing JSON.

mod hex;
mod read;
mod value;
mod write;

pub use hex::{hex, to_hex};
pub use read::{JsonError, parse};
pub use value::Json;
pub use write::write;

#[cfg(test)]
mod tests;
