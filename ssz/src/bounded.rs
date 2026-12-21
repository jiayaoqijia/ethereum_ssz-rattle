// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Lists with a limit, and vectors. The names are those of the Rust crate `ssz_types`, where `N` is a type.

use crate::fault::Fault;
use crate::laws::{Decode, Encode};
use crate::offsets::OFFSET;

/// `List[T, N]`: at most `N` values.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VariableList<T, const N: usize> {
    pub(crate) items: Vec<T>,
}

impl<T, const N: usize> VariableList<T, N> {
    /// Refuses more than `N` elements.
    pub fn new(items: Vec<T>) -> Result<VariableList<T, N>, Fault> {
        if items.len() > N {
            return Err(Fault::Limit);
        }
        Ok(VariableList { items })
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn as_slice(&self) -> &[T] {
        &self.items
    }

    pub fn into_vec(self) -> Vec<T> {
        self.items
    }
}

impl<T: Encode, const N: usize> Encode for VariableList<T, N> {
    fn is_ssz_fixed_len() -> bool {
        false
    }

    fn ssz_fixed_len() -> usize {
        OFFSET
    }

    fn ssz_bytes_len(&self) -> usize {
        self.items.ssz_bytes_len()
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        self.items.ssz_append(buf);
    }
}

impl<T: Decode, const N: usize> Decode for VariableList<T, N> {
    fn is_ssz_fixed_len() -> bool {
        false
    }

    fn ssz_fixed_len() -> usize {
        OFFSET
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<VariableList<T, N>, Fault> {
        let items = Vec::<T>::from_ssz_bytes(bytes)?;
        if items.len() > N {
            return Err(Fault::Limit);
        }
        Ok(VariableList { items })
    }
}

/// `Vector[T, N]`: just `N` values. SSZ has no vector with `N` at 0, so nothing is claimed about one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FixedVector<T, const N: usize> {
    pub(crate) items: Vec<T>,
}

impl<T, const N: usize> FixedVector<T, N> {
    /// Refuses any other number of elements than `N`.
    pub fn new(items: Vec<T>) -> Result<FixedVector<T, N>, Fault> {
        if items.len() != N {
            return Err(Fault::Scope);
        }
        Ok(FixedVector { items })
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn as_slice(&self) -> &[T] {
        &self.items
    }

    pub fn into_vec(self) -> Vec<T> {
        self.items
    }
}

impl<T: Encode, const N: usize> Encode for FixedVector<T, N> {
    fn is_ssz_fixed_len() -> bool {
        T::is_ssz_fixed_len()
    }

    fn ssz_fixed_len() -> usize {
        let each = T::ssz_fixed_len();
        if T::is_ssz_fixed_len() {
            each.saturating_mul(N)
        } else {
            OFFSET
        }
    }

    fn ssz_bytes_len(&self) -> usize {
        self.items.ssz_bytes_len()
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        self.items.ssz_append(buf);
    }
}

impl<T: Decode, const N: usize> Decode for FixedVector<T, N> {
    fn is_ssz_fixed_len() -> bool {
        T::is_ssz_fixed_len()
    }

    fn ssz_fixed_len() -> usize {
        let each = T::ssz_fixed_len();
        if T::is_ssz_fixed_len() {
            each.saturating_mul(N)
        } else {
            OFFSET
        }
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<FixedVector<T, N>, Fault> {
        let items = Vec::<T>::from_ssz_bytes(bytes)?;
        if items.len() != N {
            return Err(Fault::Scope);
        }
        Ok(FixedVector { items })
    }
}
