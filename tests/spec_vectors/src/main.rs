// Copyright 2026 The ethereum_ssz-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Runs the vectors of ethereum/ssz-specs, in the folder `fixtures` of its release.

mod files;
mod multiproof;
mod schema;
mod ssz_vectors;
mod tally;

use std::process::ExitCode;
use tally::Tally;

fn main() -> ExitCode {
    let Some(folder) = std::env::args().nth(1) else {
        eprintln!("usage: spec_vectors FOLDER");
        return ExitCode::FAILURE;
    };
    let mut tally = Tally::new();
    ssz_vectors::run(&folder, &mut tally);
    tally.print();
    if tally.failed() == 0 && tally.passed() > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
