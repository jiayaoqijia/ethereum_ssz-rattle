// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Lists.

use crate::fault::Fault;
use crate::laws::{Decode, Encode, OffsetLaws, TableLaws};
use crate::offsets::{OFFSET, Reader};

impl<T: Encode> Encode for Vec<T> {
    fn is_ssz_fixed_len() -> bool {
        false
    }

    fn ssz_fixed_len() -> usize {
        OFFSET
    }

    fn ssz_bytes_len(&self) -> usize {
        let each = if T::is_ssz_fixed_len() { 0 } else { OFFSET };
        let mut total: usize = 0;
        for item in self {
            total = total.saturating_add(each).saturating_add(item.ssz_bytes_len());
        }
        total
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        if !T::is_ssz_fixed_len() {
            let mut start = self.len().saturating_mul(OFFSET);
            for item in self {
                buf.extend_from_slice(&Reader::encode_length(start));
                start = start.saturating_add(item.ssz_bytes_len());
            }
        }
        for value in self {
            value.ssz_append(buf);
        }
    }
}

impl<T: Decode> Decode for Vec<T> {
    fn is_ssz_fixed_len() -> bool {
        false
    }

    fn ssz_fixed_len() -> usize {
        OFFSET
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<Vec<T>, Fault> {
        let width = T::ssz_fixed_len();
        let mut values = Vec::new();
        if bytes.is_empty() {
            return Ok(values);
        }
        if T::is_ssz_fixed_len() {
            if width == 0 {
                return Err(Fault::ScopeUndivided);
            }
            let mut rest = bytes;
            while !rest.is_empty() {
                let Some((front, after)) = rest.split_at_checked(width) else {
                    return Err(Fault::ScopeUndivided);
                };
                values.push(T::from_ssz_bytes(front)?);
                rest = after;
            }
        } else {
            let offsets = Reader::list_offsets(bytes, None)?;
            let mut i = 0;
            while i < offsets.starts.len() {
                values.push(T::from_ssz_bytes(offsets.body(i)?)?);
                i += 1;
            }
        }
        Ok(values)
    }
}
