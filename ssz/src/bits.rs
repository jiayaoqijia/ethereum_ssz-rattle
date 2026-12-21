// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Bit vectors and bit lists. `laws.rt` has the contracts of the methods of `Bits`.

use crate::fault::Fault;
use crate::laws::{BitLaws, Decode, Encode};

/// Has the functions on packed bits that carry contracts.
pub struct Bits;

impl BitLaws for Bits {
    fn check_vector(bytes: &[u8], count: u64) -> Result<(), Fault> {
        let rest = count % 8;
        let size = count / 8 + if rest == 0 { 0 } else { 1 };
        if bytes.len() as u64 != size {
            return Err(Fault::Scope);
        }
        if rest == 0 {
            return Ok(());
        }
        match bytes.split_last() {
            Some((last, _)) => {
                if *last >> rest != 0 {
                    return Err(Fault::PaddingBits);
                }
                Ok(())
            }
            None => Err(Fault::Scope),
        }
    }

    fn write_list(row: &[u8], count: usize, out: &mut Vec<u8>) {
        let rest = count % 8;
        if rest == 0 {
            out.extend_from_slice(row);
            out.push(1);
            return;
        }
        if let Some((last, front)) = row.split_last() {
            out.extend_from_slice(front);
            out.push(last.wrapping_add(1 << rest));
        }
    }

    fn read_list(bytes: &[u8], limit: Option<u64>) -> Result<(Vec<u8>, usize), Fault> {
        let (last, front) = match bytes.split_last() {
            Some((last, front)) => (*last, front),
            None => return Err(Fault::EmptyEncoding),
        };
        if last == 0 {
            return Err(blank(front));
        }
        let top = 7 - last.leading_zeros() as usize;
        if front.len() > usize::MAX / 8 - 1 {
            return Err(Fault::Limit);
        }
        let count = 8 * front.len() + top;
        if let Some(limit) = limit
            && count as u64 > limit
        {
            return Err(Fault::Limit);
        }
        let mut data = front.to_vec();
        if top > 0 {
            data.push(last - (1 << top));
        }
        Ok((data, count))
    }
}

/// Why a bit list is refused whose last byte is zero: its delimiter is further to the front, or there is none.
fn blank(front: &[u8]) -> Fault {
    for &byte in front {
        if byte != 0 {
            return Fault::TrailingZeros;
        }
    }
    Fault::NoDelimiter
}

/// Checks a bit vector of `length` bits.
pub fn check_bit_vector(bytes: &[u8], length: u64) -> Result<(), Fault> {
    Bits::check_vector(bytes, length)
}

/// Takes the delimiter off a bit list, which is its last bit that is set. Gives its bytes and its length.
pub fn read_bit_list(bytes: &[u8], limit: Option<u64>) -> Result<(Vec<u8>, usize), Fault> {
    Bits::read_list(bytes, limit)
}

/// Writes a bit list, whose bytes hold just `length` bits and zeros after them.
pub fn write_bit_list(data: &[u8], length: usize, out: &mut Vec<u8>) {
    Bits::write_list(data, length, out);
}

/// Bit `i` of some bytes, the lowest of each byte first.
fn bit(bytes: &[u8], i: usize) -> bool {
    match bytes.get(i / 8) {
        Some(byte) => byte >> (i % 8) & 1 == 1,
        None => false,
    }
}

fn set_bit(bytes: &mut [u8], i: usize, value: bool) {
    if let Some(byte) = bytes.get_mut(i / 8) {
        let mask = 1u8 << (i % 8);
        *byte = if value { *byte | mask } else { *byte & !mask };
    }
}

fn pack(bits: &[bool]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(bits.len().div_ceil(8));
    let mut rest = bits;
    while !rest.is_empty() {
        let mut byte = 0u8;
        let mut i = 0;
        while i < 8 && i < rest.len() {
            if rest[i] {
                byte |= 1 << i;
            }
            i += 1;
        }
        bytes.push(byte);
        rest = &rest[i..];
    }
    bytes
}

/// `Bitvector[N]`: `N` bits, eight to a byte.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BitVector<const N: usize> {
    pub(crate) bytes: Vec<u8>,
}

impl<const N: usize> BitVector<N> {
    /// Refuses any other number of bits than `N`.
    pub fn new(bits: &[bool]) -> Result<BitVector<N>, Fault> {
        if bits.len() != N {
            return Err(Fault::Scope);
        }
        Ok(BitVector { bytes: pack(bits) })
    }

    pub fn len(&self) -> usize {
        N
    }

    pub fn is_empty(&self) -> bool {
        N == 0
    }

    pub fn get(&self, i: usize) -> Option<bool> {
        if i < N { Some(bit(&self.bytes, i)) } else { None }
    }

    /// Refuses a place past the end.
    pub fn set(&mut self, i: usize, value: bool) -> Result<(), Fault> {
        if i >= N {
            return Err(Fault::Limit);
        }
        set_bit(&mut self.bytes, i, value);
        Ok(())
    }

    /// The bits, eight to a byte, with zeros after the last one.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// `Bitlist[N]`: at most `N` bits, eight to a byte.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BitList<const N: usize> {
    pub(crate) bytes: Vec<u8>,
    pub(crate) count: usize,
}

impl<const N: usize> BitList<N> {
    /// Refuses more than `N` bits.
    pub fn new(bits: &[bool]) -> Result<BitList<N>, Fault> {
        if bits.len() > N {
            return Err(Fault::Limit);
        }
        Ok(BitList { bytes: pack(bits), count: bits.len() })
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn get(&self, i: usize) -> Option<bool> {
        if i < self.count { Some(bit(&self.bytes, i)) } else { None }
    }

    /// Refuses a place past the end.
    pub fn set(&mut self, i: usize, value: bool) -> Result<(), Fault> {
        if i >= self.count {
            return Err(Fault::Limit);
        }
        set_bit(&mut self.bytes, i, value);
        Ok(())
    }

    /// The bits, eight to a byte, with zeros after the last one and no delimiter.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl<const N: usize> Encode for BitVector<N> {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        N / 8 + if N % 8 == 0 { 0 } else { 1 }
    }

    fn ssz_bytes_len(&self) -> usize {
        self.bytes.len()
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.bytes);
    }
}

impl<const N: usize> Decode for BitVector<N> {
    fn is_ssz_fixed_len() -> bool {
        true
    }

    fn ssz_fixed_len() -> usize {
        N / 8 + if N % 8 == 0 { 0 } else { 1 }
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<BitVector<N>, Fault> {
        match Bits::check_vector(bytes, N as u64) {
            Ok(()) => Ok(BitVector { bytes: bytes.to_vec() }),
            Err(fault) => Err(fault),
        }
    }
}

impl<const N: usize> Encode for BitList<N> {
    fn is_ssz_fixed_len() -> bool {
        false
    }

    fn ssz_fixed_len() -> usize {
        4
    }

    fn ssz_bytes_len(&self) -> usize {
        self.count / 8 + 1
    }

    fn ssz_append(&self, buf: &mut Vec<u8>) {
        Bits::write_list(&self.bytes, self.count, buf);
    }
}

impl<const N: usize> Decode for BitList<N> {
    fn is_ssz_fixed_len() -> bool {
        false
    }

    fn ssz_fixed_len() -> usize {
        4
    }

    fn from_ssz_bytes(bytes: &[u8]) -> Result<BitList<N>, Fault> {
        match Bits::read_list(bytes, Some(N as u64)) {
            Ok((bytes, count)) => Ok(BitList { bytes, count }),
            Err(fault) => Err(fault),
        }
    }
}
