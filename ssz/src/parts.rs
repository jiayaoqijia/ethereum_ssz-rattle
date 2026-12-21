// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What every encoder needs: room for an offset whose value isn't known yet.

/// Leaves room for an offset, which `patch_offset` fills in later.
pub fn reserve_offset(out: &mut Vec<u8>) {
    out.push(0);
    out.push(0);
    out.push(0);
    out.push(0);
}

/// Writes an offset at a place that has four bytes.
pub fn patch_offset(out: &mut [u8], at: usize, offset: usize) {
    if at < out.len() && out.len() - at >= 4 {
        let bytes = (offset as u32).to_le_bytes();
        out[at] = bytes[0];
        out[at + 1] = bytes[1];
        out[at + 2] = bytes[2];
        out[at + 3] = bytes[3];
    }
}
