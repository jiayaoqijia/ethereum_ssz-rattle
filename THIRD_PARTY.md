# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## eth-cl-rattle

By the same author, under the GNU General Public License, version 3, at commit
[`662f654fcafd02ec31337723d4696c64a150d649`](https://github.com/jiayaoqijia/eth-cl-rattle/tree/662f654fcafd02ec31337723d4696c64a150d649):

| Files | From | Changes |
|:--|:--|:--|
| `ssz/src/fault.rs` | `crates/ssz_read` | None but copyright lines |
| `ssz/src/tree.rs` | `crates/ssz` | Copyright and `use` lines |
| `ssz/src/merkle.rs`, `merkle/zeros.rs`, `proof.rs`, `tests.rs` | `crates/ssz` | Behind traits with contracts. Some loops are written anew, and trees go to depth 64 |
| `ssz/src/parts.rs`, `bits.rs`, `offsets.rs` | `crates/ssz`, `crates/ssz_read` | The same, with bit lists and vectors as types |
| `sha256/src` | `crates/hashes` | One source for one word and for eight side by side, behind traits with contracts |
| `tests/json` | `crates/json` | Copyright lines. It is built without the claim that it never panics |
| `tests/spec_vectors` | `tests/conformance` | The part for SSZ, with other `use` lines and a `main` of its own |

## openssl-rattle

By the same author, under the GNU General Public License, version 3, at commit
[`0b4a2e3a36cb7e89bdf59c57d762171b687a1cd4`](https://github.com/jiayaoqijia/openssl-rattle/tree/0b4a2e3a36cb7e89bdf59c57d762171b687a1cd4/crypto/sha256).
`sha256/specs/Fips.antt` is unchanged, and `sha256/proofs/Loads.antt` is adapted from its proofs. Neither follows a file
of OpenSSL's.

## Ethereum's specifications

The definition in `ssz/specs` follows `ssz/simple-serialize.md` and `ssz/merkle-proofs.md` of
[consensus-specs](https://github.com/ethereum/consensus-specs/tree/34ed95a58164d22b200df7ef4fb6dc1301599474)
v1.6.0-beta.0, which are under [CC0 1.0](licenses/consensus-specs/LICENSE). The comments quote short lines of it.

The names of the faults, and the order of the subtrees in a progressive tree, follow
[ssz-specs](https://github.com/ethereum/ssz-specs) v0.2.0, under the [MIT License](licenses/ssz-specs/LICENSE).

The tests read the released vectors of ssz-specs and of
[consensus-spec-tests](https://github.com/ethereum/consensus-spec-tests), which you download. No copy is in this
repository.

## The Rust crates `ethereum_ssz`, `tree_hash` and `ssz_types`

By Sigma Prime and contributors, under the [Apache License 2.0](licenses/ethereum_ssz/LICENSE).

| Files | Follow |
|:--|:--|
| `Encode`, `Decode` and `TreeHash` in `ssz/src/laws.rt`, `ssz/src/containers.rs` | The names and signatures in `ethereum_ssz` 0.10.4 and `tree_hash` 0.12.1 |
| `ssz/src/bounded.rs`, `ssz/src/bits.rs` | The names of the types in `ssz_types` 0.14.1 and `ethereum_ssz` |

`tests/oracle` and `bench/rust` depend on the crates, and `cargo` downloads them. No copy of them is in this repository.

## SHA-256

The definition in `sha256/specs/Fips.antt` follows [FIPS 180-4](https://doi.org/10.6028/NIST.FIPS.180-4), a publication
of the United States government.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
