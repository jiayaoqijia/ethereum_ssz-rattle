// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Containers, field by field. The names are those of the Rust crate `ethereum_ssz`.

use crate::fault::Fault;
use crate::laws::{
    AddField, AddKind, Decode, Encode, FindFields, NextField, OffsetLaws, WriteFields,
};
use crate::offsets::Reader;

/// Writes a container.
pub struct SszEncoder<'a> {
    pub(crate) offset: usize,
    pub(crate) buf: &'a mut Vec<u8>,
    pub(crate) waiting: Vec<u8>,
}

impl<'a> WriteFields<'a> for SszEncoder<'a> {
    fn container(buf: &'a mut Vec<u8>, num_fixed_bytes: usize) -> SszEncoder<'a> {
        SszEncoder {
            offset: num_fixed_bytes,
            buf,
            waiting: Vec::new(),
        }
    }

    fn finalize(self) {
        self.buf.extend_from_slice(&self.waiting);
    }
}

impl<'a, T: Encode> AddField<T> for SszEncoder<'a> {
    fn append(&mut self, item: &T) {
        if T::is_ssz_fixed_len() {
            item.ssz_append(self.buf);
        } else {
            let start = self.offset.saturating_add(self.waiting.len());
            self.buf.extend_from_slice(&Reader::encode_length(start));
            item.ssz_append(&mut self.waiting);
        }
    }
}

/// Takes the types of a container's fields, and finds the fields.
pub struct SszDecoderBuilder<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) sizes: Vec<Option<usize>>,
}

/// What the front of a container holds for a field: its value, or where that starts.
pub(crate) enum Piece<'a> {
    Held(&'a [u8]),
    Start(usize),
}

impl<'a> FindFields<'a> for SszDecoderBuilder<'a> {
    fn new(bytes: &'a [u8]) -> SszDecoderBuilder<'a> {
        SszDecoderBuilder {
            bytes,
            sizes: Vec::new(),
        }
    }

    fn build(self) -> Result<SszDecoder<'a>, Fault> {
        let bytes = self.bytes;
        let mut pieces = Vec::with_capacity(self.sizes.len());
        let mut rest = bytes;
        for &size in &self.sizes {
            match size {
                Some(width) => {
                    let Some((front, after)) = rest.split_at_checked(width) else {
                        return Err(Fault::ScopeTooSmall);
                    };
                    pieces.push(Piece::Held(front));
                    rest = after;
                }
                None => {
                    let (start, after) = Reader::split_offset(rest)?;
                    pieces.push(Piece::Start(start));
                    rest = after;
                }
            }
        }
        let fixed = bytes.len() - rest.len();
        let mut items = Vec::with_capacity(pieces.len());
        // Where the field after this one starts.
        let mut end = bytes.len();
        while let Some(piece) = pieces.pop() {
            match piece {
                Piece::Held(front) => items.push(front),
                Piece::Start(start) => {
                    let Some(body) = bytes.get(start..end) else {
                        return Err(if start > bytes.len() {
                            Fault::OffsetPastScope
                        } else {
                            Fault::OffsetUnordered
                        });
                    };
                    items.push(body);
                    end = start;
                }
            }
        }
        if end != fixed {
            return Err(Fault::FirstOffset);
        }
        Ok(SszDecoder { items })
    }
}

impl<'a, T: Decode> AddKind<T> for SszDecoderBuilder<'a> {
    fn add_kind(&mut self) {
        self.sizes.push(if T::is_ssz_fixed_len() {
            Some(T::ssz_fixed_len())
        } else {
            None
        });
    }
}

impl<'a> SszDecoderBuilder<'a> {
    /// Names the type of the next field. It never fails.
    pub fn register_type<T: Decode>(&mut self) -> Result<(), Fault> {
        AddKind::<T>::add_kind(self);
        Ok(())
    }
}

/// Reads the fields of a container in their order.
pub struct SszDecoder<'a> {
    /// The last field comes first.
    pub(crate) items: Vec<&'a [u8]>,
}

impl<'a, T: Decode> NextField<T> for SszDecoder<'a> {
    fn next_field(&mut self) -> Result<T, Fault> {
        match self.items.pop() {
            Some(bytes) => T::from_ssz_bytes(bytes),
            None => Err(Fault::ScopeTooSmall),
        }
    }
}

impl<'a> SszDecoder<'a> {
    /// Reads the next field.
    pub fn decode_next<T: Decode>(&mut self) -> Result<T, Fault> {
        self.next_field()
    }
}
