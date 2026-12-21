// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Reads cases and compares this library with them. A line is `TYPE BYTES ok ROOT` or `TYPE BYTES err`, with the bytes
//! and the root in hexadecimal, and `-` for no bytes. The first kind says that the bytes are the encoding of a value of
//! this type with this root, and the second that they are none.

mod containers;
mod types;

use ssz::{Decode, Encode, Root, TreeHash};
use std::process::ExitCode;

/// Decodes, encodes again, and gives the root.
pub fn check<T: Encode + Decode + TreeHash + PartialEq>(bytes: &[u8]) -> Result<Option<Root>, String> {
    let value = match T::from_ssz_bytes(bytes) {
        Ok(value) => value,
        Err(_) => return Ok(None),
    };
    if value.as_ssz_bytes() != bytes.to_vec() {
        return Err("encodes to other bytes".to_string());
    }
    if value.ssz_bytes_len() != bytes.len() {
        return Err("says another length".to_string());
    }
    Ok(Some(value.tree_hash_root()))
}

fn digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    if text == "-" {
        return Some(bytes);
    }
    let digits = text.as_bytes();
    let mut i = 0;
    while i + 1 < digits.len() {
        bytes.push(16 * digit(digits[i])? + digit(digits[i + 1])?);
        i += 2;
    }
    Some(bytes)
}

fn run(line: &str) -> Result<(), String> {
    let words: Vec<&str> = line.split(' ').collect();
    if words.len() < 3 {
        return Err("no case".to_string());
    }
    let bytes = unhex(words[1]).ok_or("no hexadecimal".to_string())?;
    let found = types::by_name(words[0], &bytes)?;
    let expected = if words[2] == "ok" && words.len() == 4 { unhex(words[3]) } else { None };
    match (found, expected) {
        (Some(root), Some(expected)) => {
            if root.to_vec() == expected { Ok(()) } else { Err("has another root".to_string()) }
        }
        (None, None) => Ok(()),
        (Some(_), None) => Err("is accepted".to_string()),
        (None, Some(_)) => Err("is refused".to_string()),
    }
}

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    let mut passed: usize = 0;
    let mut failed: usize = 0;
    for path in &paths {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(_) => {
                eprintln!("can't read {path}");
                return ExitCode::FAILURE;
            }
        };
        for line in text.lines() {
            match run(line) {
                Ok(()) => passed += 1,
                Err(reason) => {
                    failed += 1;
                    if failed <= 20 {
                        let shown: String = line.chars().take(150).collect();
                        println!("FAILED {reason}: {shown}");
                    }
                }
            }
        }
    }
    println!("{passed} passed, {failed} failed");
    if failed == 0 && passed > 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
