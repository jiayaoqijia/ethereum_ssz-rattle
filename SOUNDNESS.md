# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**No function panics, and each one ends**, whatever its input. That holds for all of `ssz` and `sha256`.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests` and `bench`.

**Results are right for the contracts in [`ssz/src/laws.rt`](ssz/src/laws.rt) and
[`sha256/src/laws.rt`](sha256/src/laws.rt).** The definition is [`ssz/specs`](ssz/specs), after
`ssz/simple-serialize.md` and `ssz/merkle-proofs.md` of Ethereum's consensus-specs v1.6.0-beta.0.

- **Writing.** The bytes are the serialization of the value, if that is shorter than 2^32 bytes. This covers `u8` to
  `u128`, `bool`, `[u8; N]`, `Vec`, `VariableList`, `FixedVector`, `BitVector`, `BitList`, and any nesting of them.
- **Reading.** If a value comes out, the bytes are its serialization, and the value is one of the type: a list is within
  its limit, and a bit vector has no bits behind its end. In the other direction, the serialization of any such value is
  read, and gives that value.
- **Offsets.** A table is accepted just if it is in order and in range.
- **Containers.** Each step of writing and reading has a contract. That a container of yours is right follows from
  them, but you have to state and prove it. [`example`](example) does.
- **Roots.** `tree_hash_root` is `hash_tree_root` of the standard for the types above, except for `Vec`, which has no
  limit and so no root. This includes packing, padding with zeros, and the length of a list.
- **Merkle proofs.** `root_from_branch` is `calculate_merkle_root`, and `is_valid_branch` says yes just if the branch
  has the right length and leads to the root. `branch_of` gives a branch that does.
- **SHA-256** of 64 bytes, for one pair of nodes and for eight at once, as FIPS 180-4 defines it.

No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.
A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the roots of progressive trees right (EIP-7916)? | The vectors of ssz-specs |
| Does `tree::Tree` give the same root as hashing it all again? | Unit tests |
| Do `new`, `get` and `set` of bit lists and bit vectors do what their names say? | One unit test for each type, with rows of 13 bits |
| Does `VariableList::new` give a value within its limit? | It checks that, but has no contract, so a proof about your program can't use it. A value that was read is known to fit |
| Do the free functions, such as `merkleize`, give the right result? | They only call a method that has a contract. Rattle gives them none, so in a proof use the method |
| Is the kind of a fault right? | The vectors of ssz-specs. The proofs only say when something is refused |
| Are `join`, `progressive_index` and `root_from_padded_branch` right? | The vectors of ssz-specs, and for the last one a unit test |
| Is an encoding of 2^32 bytes or more refused? | No. Writing one gives wrong offsets, without a word |
| Is a type of size 0 handled? | SSZ has none. Nothing is claimed of a list or a vector of such values |
| Can someone find two values with the same root? | It would take a collision of SHA-256. For branches, [`Binding.antt`](ssz/specs/Lemmas/Binding.antt) proves that. For whole values, nothing is proved |
| Does it take the same time for all inputs? | Nothing is claimed, and it doesn't |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crates do? | 47,770 cases give the same results. The contracts say nothing of the crates |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

### What Cargo builds

The `.rs` files are the same for both builds, but nothing is proved of what Cargo makes of them. Two files differ:

- `cargo/laws.rs` declares the traits without their contracts. If it says something else than `laws.rt`, Cargo's program
  is another one. A default method, such as `as_ssz_bytes`, is in both files.
- `sha256/src/lanes.rs` stands in for the eight-lane vectors of Rattle's library. Only `cargo test` checks it.

## What the proofs rest on

- **The definition.** If it copied the standard wrongly, the code would be wrong too, and the proofs would hold. Against
  that, the tests compare the code with the vectors of ethereum/consensus-spec-tests and ethereum/ssz-specs.
- **Which standard.** consensus-specs v1.7.0 removed the document. SSZ is now defined by the Python program in
  [ssz-specs](https://github.com/ethereum/ssz-specs). The proofs don't refer to that.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want. All contracts
  about values ask that `known` is true, which an `impl Meaning` sets. An empty one makes them say nothing.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run the proved library, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
