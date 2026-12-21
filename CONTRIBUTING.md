# Contributing

Issues and pull requests are welcome. For a large change, please open an issue first.

For a security problem, see [SECURITY.md](SECURITY.md) instead.

## Setting up

The build and the proofs need Rattle on x86-64 Linux. The [quickstart](README.md#quickstart) says how to get it. The
unit tests and the test cases also need stable Rust.

## What a change needs

1. `bazel build //...` ends with exit status 0. It checks every proof, and nothing else gives a verdict.
   `bazel run //ssz:ssz.dev` is faster, and lists the goals that are still open.
2. `cargo test --release --all` passes, since the sources have to compile with stable Rust too.
3. The other commands of the [quickstart](README.md#quickstart) pass, which compare the results with those of the Rust
   crates and with Ethereum's vectors.
4. There are no axioms, no `unproved`, no `proved = False`, and no contract that promises less than before.
5. New behaviour comes with a contract and a test.

Read the contract of each function that you change as a caller would. If it got weaker, say so and why. The
[skill](skills/ethereum_ssz-rattle/SKILL.md) in this repository and [Rattle's
own](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) help if you work with
an AI model.

There is no CI, because checking the proofs needs a large machine. Please say in the pull request which commands you
ran. If you can't run the build, say so, and a maintainer will.

## Two builds of the same sources

Bazel starts from `total.rt`, and Cargo from `lib.rs`. A new module has to be named in both.

A `.rs` file can't hold a contract, so the contracts are on traits, which `laws.rt` declares. Cargo can't read that
file. `cargo/laws.rs` declares the same traits for it, without the ghosts and the clauses. After a change of one, change
the other by hand:

- A trait that has only ghosts, such as `Meaning`, is empty there, with an impl for every type.
- `Decode` needs `Sized` there.
- The body of a default method has to be the same in both.

## Code

- Keep the names and the behaviour of the Rust crates, so that a program can move from one to the other.
- No `unsafe` and no dependencies.
- A contract speaks of the standard's words in `specs`, with a comment that quotes the line it follows.

## Commits and pull requests

- Start a commit's subject with the part that it changes, such as `specs: add a law`.
- One change per pull request. A bug fix comes with a test that fails without it.

## License

Your contribution will be under the [GNU General Public License, version 3](LICENSE), like the rest. Start each new
source file with the two lines that the others have. If you take code from elsewhere, say so in the file, and add its
license to `licenses` and its source to [THIRD_PARTY.md](THIRD_PARTY.md).
