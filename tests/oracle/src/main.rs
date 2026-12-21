// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test: random values of each type and what the crates `ethereum_ssz` and `tree_hash` make
//! of them, and then changed bytes, with what those crates say of them.
//!
//! A line is `TYPE BYTES ok ROOT` or `TYPE BYTES err`, as in `tests/vector_test/src/main.rs`.

mod containers;
mod types;

use alloy_primitives::{U128, U256};
use ssz::{Decode, Encode};
use ssz_types::typenum::Unsigned;
use ssz_types::{BitList, BitVector, FixedVector, VariableList};
use std::fmt::Debug;
use std::io::Write;
use tree_hash::TreeHash;

/// SplitMix64.
pub struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    /// The length of a list: often none, full, or short.
    fn length(&mut self, limit: usize) -> usize {
        match self.below(8) {
            0 => 0,
            1 => limit,
            2 | 3 => self.below(limit + 1),
            _ => self.below(limit.min(20) + 1),
        }
    }
}

pub trait Sample {
    fn sample(random: &mut Random) -> Self;
}

macro_rules! number {
    ($($kind:ty),*) => {
        $(impl Sample for $kind {
            fn sample(random: &mut Random) -> $kind {
                match random.below(6) {
                    0 => 0,
                    1 => <$kind>::MAX,
                    _ => random.next() as $kind,
                }
            }
        })*
    };
}

number!(u8, u16, u32, u64);

impl Sample for bool {
    fn sample(random: &mut Random) -> bool {
        random.next() % 2 == 1
    }
}

impl Sample for U128 {
    fn sample(random: &mut Random) -> U128 {
        U128::from_limbs([random.next(), random.next()])
    }
}

impl Sample for U256 {
    fn sample(random: &mut Random) -> U256 {
        U256::from_limbs([random.next(), random.next(), random.next(), random.next()])
    }
}

impl<T: Sample + Clone + Default, N: Unsigned> Sample for FixedVector<T, N> {
    fn sample(random: &mut Random) -> FixedVector<T, N> {
        FixedVector::new((0..N::to_usize()).map(|_| T::sample(random)).collect()).unwrap()
    }
}

impl<T: Sample, N: Unsigned> Sample for VariableList<T, N> {
    fn sample(random: &mut Random) -> VariableList<T, N> {
        let len = random.length(N::to_usize());
        VariableList::new((0..len).map(|_| T::sample(random)).collect()).unwrap()
    }
}

impl<N: Unsigned + Clone> Sample for BitVector<N> {
    fn sample(random: &mut Random) -> BitVector<N> {
        let mut bits = BitVector::new();
        for i in 0..N::to_usize() {
            bits.set(i, bool::sample(random)).unwrap();
        }
        bits
    }
}

impl<N: Unsigned + Clone> Sample for BitList<N> {
    fn sample(random: &mut Random) -> BitList<N> {
        let mut bits = BitList::with_capacity(random.length(N::to_usize())).unwrap();
        for i in 0..bits.len() {
            bits.set(i, bool::sample(random)).unwrap();
        }
        bits
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Changes bytes in one of the ways that readers get wrong.
fn change(bytes: &mut Vec<u8>, random: &mut Random) {
    let at = random.below(bytes.len() + 1);
    match random.below(9) {
        0 => bytes.truncate(at),
        1 => bytes.push(random.next() as u8),
        2 => bytes.push(0),
        3 => {
            bytes.pop();
        }
        4 => bytes.insert(at, random.next() as u8),
        5 if at < bytes.len() => bytes[at] ^= 1 << random.below(8),
        // An offset, or what may be one, by a little more or less.
        6 | 7 if bytes.len() >= 4 => {
            let at = random.below((bytes.len() / 4).min(8)) * 4;
            let at = at + random.below((bytes.len() - at - 3).min(4));
            let mut word = [0; 4];
            word.copy_from_slice(&bytes[at..at + 4]);
            let step = [1, 2, 4, u32::MAX, u32::MAX - 1, u32::MAX - 3, 1 << 31, 1 << 16][random.below(8)];
            bytes[at..at + 4].copy_from_slice(&u32::from_le_bytes(word).wrapping_add(step).to_le_bytes());
        }
        _ => {
            if let Some(last) = bytes.last_mut() {
                *last = [0, 1, 0x80, 0xff][random.below(4)];
            }
        }
    }
}

/// The lines of one type.
pub fn write<T: Encode + Decode + TreeHash + Sample + PartialEq + Debug>(
    name: &str,
    out: &mut impl Write,
    random: &mut Random,
) {
    for _ in 0..40 {
        let value = T::sample(random);
        let bytes = value.as_ssz_bytes();
        assert_eq!(T::from_ssz_bytes(&bytes).unwrap(), value);
        line::<T>(name, &bytes, out);
        for _ in 0..6 {
            let mut changed = bytes.clone();
            for _ in 0..=random.below(2) {
                change(&mut changed, random);
            }
            line::<T>(name, &changed, out);
        }
    }
    line::<T>(name, &[], out);
}

fn line<T: Decode + Encode + TreeHash>(name: &str, bytes: &[u8], out: &mut impl Write) {
    match T::from_ssz_bytes(bytes) {
        Ok(value) => {
            if value.as_ssz_bytes() != bytes {
                println!("the crate reads {name} from bytes that it wouldn't write: {}", hex(bytes));
            }
            writeln!(out, "{name} {} ok {}", hex(bytes), hex(value.tree_hash_root().as_slice())).unwrap()
        }
        Err(_) => writeln!(out, "{name} {} err", hex(bytes)).unwrap(),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261221 };
    for name in types::NAMES {
        types::by_name(name, &mut out, &mut random);
    }
}
