// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Numbers, booleans and byte arrays.

use crate::fault::Fault;
use crate::laws::{Decode, Encode};

impl Encode for u8 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        1
    }

    fn ssz_bytes_len(&self) -> usize {
        1
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Decode for u8 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        1
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<u8, Fault> {
        match bytes.as_array::<1>() {
            Some(bytes) => Ok(u8::from_le_bytes(*bytes)),
            None => Err(Fault::Scope),
        }
    }
}

impl Encode for u16 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        2
    }

    fn ssz_bytes_len(&self) -> usize {
        2
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Decode for u16 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        2
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<u16, Fault> {
        match bytes.as_array::<2>() {
            Some(bytes) => Ok(u16::from_le_bytes(*bytes)),
            None => Err(Fault::Scope),
        }
    }
}

impl Encode for u32 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        4
    }

    fn ssz_bytes_len(&self) -> usize {
        4
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Decode for u32 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        4
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<u32, Fault> {
        match bytes.as_array::<4>() {
            Some(bytes) => Ok(u32::from_le_bytes(*bytes)),
            None => Err(Fault::Scope),
        }
    }
}

impl Encode for u64 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        8
    }

    fn ssz_bytes_len(&self) -> usize {
        8
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Decode for u64 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        8
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<u64, Fault> {
        match bytes.as_array::<8>() {
            Some(bytes) => Ok(u64::from_le_bytes(*bytes)),
            None => Err(Fault::Scope),
        }
    }
}

impl Encode for u128 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        16
    }

    fn ssz_bytes_len(&self) -> usize {
        16
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Decode for u128 {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        16
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<u128, Fault> {
        match bytes.as_array::<16>() {
            Some(bytes) => Ok(u128::from_le_bytes(*bytes)),
            None => Err(Fault::Scope),
        }
    }
}

impl Encode for bool {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        1
    }

    fn ssz_bytes_len(&self) -> usize {
        1
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.push(if *self { 1 } else { 0 });
    }
}

impl Decode for bool {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        1
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<bool, Fault> {
        if bytes.len() != 1 {
            return Err(Fault::Scope);
        }
        match bytes[0] {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Fault::NotABit),
        }
    }
}

impl<const N: usize> Encode for [u8; N] {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        N
    }

    fn ssz_bytes_len(&self) -> usize {
        N
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self);
    }
}

impl<const N: usize> Decode for [u8; N] {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        N
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<[u8; N], Fault> {
        match bytes.as_array::<N>() {
            Some(bytes) => Ok(*bytes),
            None => Err(Fault::Scope),
        }
    }
}
