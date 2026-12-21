// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times reading, writing and roots. This file also compiles against the Rust crates with which it compares: see
// README.md.

use crate::kinds::{Containers, Decode, Encode, FixedTestStruct, Hashes, List, Lists, Numbers, TreeHash};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best / 10 / rounds;
    println!("{:<44} {:>8}.{:02} us", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

macro_rules! three {
    ($name:expr, $kind:ty, $value:expr, $rounds:expr) => {{
        println!("{}", $name);
        let value: $kind = $value;
        let bytes = value.as_ssz_bytes();
        time!("  write", $rounds, {
            black_box(black_box(&value).as_ssz_bytes());
        });
        time!("  read", $rounds, {
            black_box(<$kind>::from_ssz_bytes(black_box(&bytes[..])).is_ok());
        });
        time!("  root", $rounds, {
            black_box(black_box(&value).tree_hash_root());
        });
    }};
}

pub fn all() {
    let mut numbers: Vec<u64> = Vec::new();
    let mut hashes: Vec<[u8; 32]> = Vec::new();
    let mut containers: Vec<FixedTestStruct> = Vec::new();
    for i in 0..16384u64 {
        numbers.push(i * i);
        if i < 8192 {
            hashes.push([i as u8; 32]);
        }
        if i < 1024 {
            containers.push(FixedTestStruct { a: i as u8, b: i * i, c: i as u32 });
        }
    }
    let mut lists = Vec::new();
    for i in 0..1024usize {
        lists.push(List::new(numbers[i..i + i % 129].to_vec()).unwrap());
    }
    three!("16,384 numbers of 64 bits", Numbers, Numbers::new(numbers).unwrap(), 50);
    three!("8,192 hashes of 32 bytes", Hashes, Hashes::new(hashes).unwrap(), 20);
    three!("1,024 lists of 0 to 128 numbers", Lists, Lists::new(lists).unwrap(), 20);
    three!("1,024 containers of three numbers", Containers, Containers::new(containers).unwrap(), 50);
}
