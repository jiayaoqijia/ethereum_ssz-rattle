// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Offsets, which say where the parts with no fixed size start. `laws.rt` has the contracts of the methods
// here. The functions below them only pass on to these.

use crate::fault::Fault;
use crate::laws::{OffsetLaws, TableLaws};

/// The width of an offset.
pub const OFFSET: usize = 4;

/// The offsets in an encoding.
pub struct Offsets<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) starts: Vec<usize>,
}

impl<'a> Offsets<'a> {
    pub fn new(bytes: &'a [u8]) -> Offsets<'a> {
        Offsets {
            bytes,
            starts: Vec::new(),
        }
    }

    pub fn push(&mut self, start: usize) {
        self.starts.push(start);
    }

    pub fn count(&self) -> usize {
        self.starts.len()
    }
}

impl<'a> TableLaws<'a> for Offsets<'a> {
    /// Checks that the bodies follow each other from the end of the fixed part on,
    /// up to the end of the input.
    fn check(&self, fixed: usize) -> Result<(), Fault> {
        let Some((&first, after)) = self.starts.split_first() else {
            return Ok(());
        };
        if first != fixed {
            return Err(Fault::FirstOffset);
        }
        let mut last = first;
        for &start in after {
            if last > start {
                return Err(Fault::OffsetUnordered);
            }
            last = start;
        }
        if last > self.bytes.len() {
            return Err(Fault::OffsetPastScope);
        }
        Ok(())
    }

    /// A body. After `check`, each one is there.
    fn body(&self, i: usize) -> Result<&'a [u8], Fault> {
        let Some(&start) = self.starts.get(i) else {
            return Err(Fault::OffsetPastScope);
        };
        let end = match self.starts.get(i + 1) {
            Some(&end) => end,
            None => self.bytes.len(),
        };
        match self.bytes.get(start..end) {
            Some(body) => Ok(body),
            None => Err(Fault::OffsetPastScope),
        }
    }
}

/// Has the functions on offsets that carry contracts.
pub struct Reader;

impl OffsetLaws for Reader {
    fn encode_length(len: usize) -> [u8; 4] {
        (len as u32).to_le_bytes()
    }

    /// Reads the offset that the input starts with, and gives the rest.
    fn split_offset(bytes: &[u8]) -> Result<(usize, &[u8]), Fault> {
        match bytes.split_first_chunk::<OFFSET>() {
            Some((offset, rest)) => Ok((u32::from_le_bytes(*offset) as usize, rest)),
            None => Err(Fault::ScopeTooSmall),
        }
    }

    /// Reads the table at the start of a list of elements with no fixed size. Its first
    /// offset says how many there are. The input isn't empty.
    fn list_offsets(bytes: &[u8], limit: Option<u64>) -> Result<Offsets<'_>, Fault> {
        let (first, _) = Reader::split_offset(bytes)?;
        if first < OFFSET {
            return Err(Fault::OffsetBelowTable);
        }
        if first % OFFSET != 0 {
            return Err(Fault::OffsetUnaligned);
        }
        if first > bytes.len() {
            return Err(Fault::OffsetPastScope);
        }
        let count = first / OFFSET;
        if let Some(limit) = limit
            && count as u64 > limit
        {
            return Err(Fault::Limit);
        }
        Reader::vector_offsets(bytes, count)
    }

    /// Reads the table of a vector of `count` elements with no fixed size.
    fn vector_offsets(bytes: &[u8], count: usize) -> Result<Offsets<'_>, Fault> {
        if bytes.len() / OFFSET < count {
            return Err(Fault::ScopeTooSmall);
        }
        let mut starts = Vec::with_capacity(count);
        let mut rest = bytes;
        let mut i = 0;
        while i < count {
            let (start, after) = Reader::split_offset(rest)?;
            starts.push(start);
            rest = after;
            i += 1;
        }
        let offsets = Offsets { bytes, starts };
        offsets.check(OFFSET * count)?;
        Ok(offsets)
    }
}

/// Reads the offset that the input starts with, and gives the rest.
pub fn split_offset(bytes: &[u8]) -> Result<(usize, &[u8]), Fault> {
    Reader::split_offset(bytes)
}

/// Reads the table at the start of a list of elements with no fixed size.
pub fn list_offsets(bytes: &[u8], limit: Option<u64>) -> Result<Offsets<'_>, Fault> {
    Reader::list_offsets(bytes, limit)
}

/// Reads the table of a vector of `count` elements with no fixed size.
pub fn vector_offsets(bytes: &[u8], count: usize) -> Result<Offsets<'_>, Fault> {
    Reader::vector_offsets(bytes, count)
}

/// How many elements of `width` bytes the input of a list holds.
pub fn list_count(bytes: &[u8], width: usize, limit: Option<u64>) -> Result<usize, Fault> {
    if width == 0 || bytes.len() % width != 0 {
        return Err(Fault::ScopeUndivided);
    }
    let count = bytes.len() / width;
    if over(count, limit) {
        return Err(Fault::Limit);
    }
    Ok(count)
}

pub(crate) fn over(count: usize, limit: Option<u64>) -> bool {
    match limit {
        Some(limit) => count as u64 > limit,
        None => false,
    }
}
