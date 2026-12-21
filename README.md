<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ethereum_ssz-rattle</h1>

<p align="center">
  <strong>Ethereum's Simple Serialize: bytes, hash tree roots and Merkle proofs, proved against the written standard</strong>
  <br />
  With names from the Rust crates <a href="https://github.com/sigp/ethereum_ssz"><code>ethereum_ssz</code></a>, <a href="https://github.com/sigp/tree_hash"><code>tree_hash</code></a> and <a href="https://github.com/sigp/ssz_types"><code>ssz_types</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ethereum__ssz%200.10.4-47%2C770%20cases-blue" alt="tested against ethereum_ssz 0.10.4: 47,770 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> - **Tested and not proved:** progressive lists (EIP-7916), the tree that remembers its nodes, setting and getting
>   single bits, which kind of error a refusal gives, and that the results are those of the Rust crates. For all of the
>   code it is proved that it has no undefined behaviour, never panics and always ends.
> - **The proofs are about what Rattle builds.** Cargo builds the same sources, without any proof.
> - **Missing:** derive macros, unions, tuples and `Option`. [The rest](#what-is-missing).

Ethereum's consensus layer writes its blocks, states and messages in SSZ, and names each of them by a hash, the root of
a Merkle tree. This library reads and writes these bytes, computes the roots, and makes and checks Merkle proofs. Its
code is in the part of Rust that Rattle understands, so stable Rust compiles it too.

```rust
let message = VariableList::<u64, 16>::new(vec![1, 2, 3])?;
let bytes = message.as_ssz_bytes();
let again = VariableList::<u64, 16>::from_ssz_bytes(&bytes)?;
assert!(again.as_slice() == [1, 2, 3] && again.tree_hash_root() == message.tree_hash_root());

// Four leaves of a tree, its root, and a proof that the last leaf is in it
let leaves = [message.tree_hash_root(), [1; 32], [2; 32], [3; 32]];
let root = merkleize(&leaves, 4);
let branch = branch_of(&leaves, 2, 3);
assert!(is_valid_branch(&leaves[3], &branch, 2, 3, &root));
```

[`example`](example/src/main.rt) also has a container of its own, with proofs of its bytes and its root.

| Claim | Basis |
|:--|:--|
| Integers, booleans, byte arrays, vectors, lists, bit vectors and bit lists are written as the [standard](https://github.com/ethereum/consensus-specs/blob/34ed95a58164d22b200df7ef4fb6dc1301599474/ssz/simple-serialize.md) says | **Proved**, for encodings below 2^32 bytes |
| Reading accepts just the bytes that writing gives, and gives the value back. Offsets out of order or out of range are refused | **Proved**, also for lists of lists |
| The roots of these types are those of the standard, with SHA-256 as FIPS 180-4 defines it | **Proved** |
| A Merkle branch is accepted just if it leads from the leaf to the root, and `branch_of` makes one that does | **Proved** |
| Nothing reads or writes memory that it shouldn't, no call panics, and each one ends | **Proved**, for every input |
| It agrees with the Rust crates, in 47,770 cases, with 2,180 vectors of Ethereum's consensus-spec-tests and with 575 of ssz-specs | **Tested** |
| Roots take 0.3 to 0.8 times as long as with the Rust crates. Reading a list of small containers takes over 20 times as long | **Measured**, on one machine |
| The time of a call doesn't depend on the bytes | **No claim** |

**Related work.** [EthLib](https://github.com/ethereum/EthLib) has a specification of SSZ in Lean with proofs about it,
which [ssz-specs](https://github.com/ethereum/ssz-specs) checks against its test vectors. We found no other SSZ library
in Rattle with a contract for its results. This one comes out of
[eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle), by the same author, where only the absence of panics and
undefined behaviour is proved.

## Features

- **Writing and reading** with `Encode` and `Decode`: `u8` to `u128`, `bool`, `[u8; N]`, `Vec<T>`, `VariableList<T, N>`,
  `FixedVector<T, N>`, `BitVector<N>` and `BitList<N>`.
- **Containers** field by field, with `SszEncoder` and `SszDecoderBuilder`. Your own type can say what its encoding is,
  and lists of it are then proved too.
- **Roots** with `TreeHash`, and the functions below it, such as `merkleize`, `merkle_root` and `mix_in_length`.
- **Merkle proofs**: `branch_of`, `is_valid_branch`, `root_from_branch`, and generalized indices.
- **A tree that remembers its nodes**, for roots of large lists that change a little. It is tested only.
- **SHA-256 for eight pairs of nodes at once**, proved, as a crate of its own.
- **No `unsafe`**, and no dependencies.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/ethereum_ssz-rattle.git
cd ethereum_ssz-rattle
```

Then check every proof, and run the tests. This also needs stable Rust (tested with 1.97):

```bash
bazel build //...
bazel run //example
cargo test --release --all

# Write test cases with the Rust crates, and replay them with the proved library
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/oracle.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/oracle.txt

# The vectors of ethereum/ssz-specs, 1 MB
(cd tests/vectors && curl -fsSLO https://github.com/ethereum/ssz-specs/releases/download/v0.2.0/ssz-test-vectors-v0.2.0.tar.gz)
echo "a4431f19f99b6f153517cc53c96a0aba6e0713255e7283f795452b13ca91a776  tests/vectors/ssz-test-vectors-v0.2.0.tar.gz" | sha256sum -c
tar -xzf tests/vectors/ssz-test-vectors-v0.2.0.tar.gz -C tests/vectors
bazel run //tests/spec_vectors -- $PWD/tests/vectors/fixtures

# Those of ethereum/consensus-spec-tests, 93 MB
(cd tests/vectors && curl -fsSLO https://github.com/ethereum/consensus-spec-tests/releases/download/v1.6.0-alpha.6/general.tar.gz)
echo "ef0916b9a86e08edfbb95627c6af0169dbe2fa363dd3ba418faf22c4bf170ce2  tests/vectors/general.tar.gz" | sha256sum -c
tar -xzf tests/vectors/general.tar.gz -C tests/vectors
python3 -I tests/convert.py tests/vectors/tests/general/phase0/ssz_generic > tests/vectors/generic.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/generic.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about two minutes on 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ethereum_ssz_rattle")
local_path_override(module_name = "ethereum_ssz_rattle", path = "../ethereum_ssz-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ethereum_ssz_rattle//ssz",
    ],
)
```

With Cargo alone, a path to the folder `ssz` is enough: `ssz = { path = "../ethereum_ssz-rattle/ssz" }`. That build has
no proof.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of SSZ on numbers and lists of bytes, in [`ssz/specs`](ssz/specs). It follows
[`simple-serialize.md`](https://github.com/ethereum/consensus-specs/blob/34ed95a58164d22b200df7ef4fb6dc1301599474/ssz/simple-serialize.md)
and
[`merkle-proofs.md`](https://github.com/ethereum/consensus-specs/blob/34ed95a58164d22b200df7ef4fb6dc1301599474/ssz/merkle-proofs.md)
in version 1.6.0-beta.0 of Ethereum's consensus-specs. These are its main parts:

```
little (suc count) value = value % 256 ∷ little count (value / 256)

fixed_parts at (Fixed bytes ∷ parts) = bytes ++ fixed_parts at parts
fixed_parts at (Variable bytes ∷ parts) = little 4 at ++ fixed_parts (at + length bytes) parts

serialize parts = fixed_parts (fixed_lengths parts) parts ++ variable_parts parts

tree_root (suc depth) leaves =
    both (tree_root depth (take (2 ^ depth) leaves)) (tree_root depth (drop (2 ^ depth) leaves))

merkleize depth chunks = tree_root depth (chunks ++ replicate (2 ^ depth - length chunks) zero_chunk)
```

`both` is SHA-256 of two nodes, as [`sha256/specs/Fips.antt`](sha256/specs/Fips.antt) defines it after FIPS 180-4.

```mermaid
flowchart LR
    src["<b>ssz/src, sha256/src</b><br/>Rust, with contracts in <b>laws.rt</b>"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ssz/specs, sha256/specs</b><br/>the standards as definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ssz/proofs, sha256/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    src -. "stable Rust, no proof" .-> cargo["cargo build"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A Rust file can't hold a contract, but a trait's contract binds each of its impls. So the contracts are on the traits in
[`ssz/src/laws.rt`](ssz/src/laws.rt), and the code is in `.rs` files.

| Function | Promise |
|:--|:--|
| `ssz_append`, `as_ssz_bytes` | They write the value's serialization, if it is shorter than 2^32 bytes |
| `from_ssz_bytes` | A value comes out only if the bytes are its serialization. The serialization of a value of the type is never refused, if it is shorter than 2^32 bytes |
| `split_offset`, `list_offsets`, `vector_offsets` | A table of offsets is accepted just if the first one points behind the table, none is below the one before it, and the last one isn't past the end |
| `SszEncoder`, `SszDecoderBuilder`, `SszDecoder` | The same for the fields of a container, one contract for each field |
| `merkleize`, `bytes_root`, `mix_in_length` | The root that the standard defines, up to a limit of 2^64 - 1 chunks |
| `tree_hash_root` | `hash_tree_root`, for all types in the list of [features](#features), and for lists of them |
| `climb`, `root_from_branch`, `is_valid_branch` | The root of a branch is `calculate_merkle_root`. A branch is valid just if it has the right length and leads to the root |
| `branch_of` | The branch leads from the leaf to the root of the tree |
| `Sha256::pair`, `pairs`, `level` | SHA-256 of two nodes, of eight pairs, and of a level of a tree |

The contracts are on methods of traits. A free function such as `merkleize` only passes on to `Merkle::merkleize`, and
Rattle attaches no contract to it. The same holds for `VariableList::new` and the other functions that aren't in a
trait. In a program with contracts, call the methods.

One more theorem isn't about the code:
[`Binding.antt`](ssz/specs/Lemmas/Binding.antt) shows that two branches of the same length, from the same index to the
same root, have the same leaf, or else their nodes contain two inputs with the same SHA-256.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the standard, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`example`](example) is such a program.

**The proofs say nothing about time.** Comparing two roots stops at the first byte that differs, and reading stops at
the first fault. A program can still end because it has no stack or heap left: a type that contains lists of lists needs
memory for all of them, though never for more elements than the input has bytes.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| SSZ | 2,003 | 497 | 2,941 |
| SHA-256 | 390 | 182 | 1,297 |

The code of SSZ includes 263 lines with the roots of trees of zeros. The largest parts of the proofs are that a list
with offsets is read and written the same way, and that hashing only the chunks that are there, level by level, gives
the root of the whole padded tree.

## Design

```mermaid
flowchart TB
    subgraph front["what a program uses"]
        encode["<b>Encode</b><br/>Decode"]
        tree["<b>TreeHash</b>"]
        proof["<b>branch_of</b><br/>is_valid_branch"]
    end
    encode --> lists["lists, vectors,<br/>containers"]
    encode --> bits["bit lists,<br/>bit vectors"]
    lists --> offsets["<b>offsets</b><br/>in order, in range"]
    tree --> pack["<b>pack</b><br/>32-byte chunks"]
    pack --> merkle["<b>merkleize</b><br/>level by level"]
    proof --> merkle
    merkle --> zeros["table of<br/>zero roots"]
    merkle --> sha["<b>sha256</b><br/>one pair, or eight at once"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class offsets,pack,merkle,bits,lists step
    class sha,zeros done
```

Reading checks a whole table of offsets before it reads any body, so a list never gets more elements than the input has
bytes. A tree is hashed level by level, and only over the chunks that are there. The roots of its empty parts come from
a table, and the proof checker computes that table again from SHA-256.

`laws.rt` declares the traits with their contracts. Cargo can't read it, so `cargo/laws.rs` has the same traits without
them.

## API

| Part | Available |
|:--|:--|
| `Encode` | `is_ssz_fixed_len`, `ssz_fixed_len`, `ssz_bytes_len`, `ssz_append`, `as_ssz_bytes` |
| `Decode` | `is_ssz_fixed_len`, `ssz_fixed_len`, `from_ssz_bytes` |
| `SszEncoder`, `SszDecoderBuilder`, `SszDecoder` | `container`, `append`, `finalize`, `new`, `register_type`, `build`, `decode_next` |
| `TreeHash` | `tree_hash_root`, `tree_hash_packing_factor`, `is_basic` |
| `VariableList<T, N>`, `FixedVector<T, N>` | `new`, `len`, `is_empty`, `as_slice`, `into_vec`, and the traits |
| `BitVector<N>`, `BitList<N>` | `new`, `len`, `is_empty`, `get`, `set`, `as_bytes`, and the traits |
| Roots | `merkle_root`, `merkleize`, `bytes_root`, `container_root`, `mix_in_length`, `mix_in_selector`, and in `merkle` `root_at_depth`, `zero_root`, `chunks_of`, `number_chunk` and `depth_for` |
| Merkle proofs | `branch_of`, `is_valid_branch`, and in `proof` `root_from_branch`, `depth_of` and `join` |
| Offsets | `split_offset`, `list_offsets`, `vector_offsets`, `list_count`, `check_bit_vector`, `read_bit_list`, `write_bit_list` |
| Tested only | `merkleize_progressive`, `tree::Tree`, and in `proof` `branch_in_progressive`, `progressive_index` and `root_from_padded_branch` |

### What is missing

- The derive macros. A container takes about 50 lines by hand, and [`example`](example/src/main.rt) has them.
- Unions, tuples, `Option`, and progressive types with `Encode` and `Decode`. For a union there are only
  `mix_in_selector` and the names of its faults.
- `U256`, `Address` and the other types of `alloy-primitives`. A `uint256` is a `[u8; 32]`, the lowest byte first.
- `tree_hash_type` and `tree_hash_packed_encoding`. `is_basic` stands for the first.
- `MerkleHasher`, `merkleize_padded` and `BitVectorDynamic`.
- The operations of `ssz_types` on whole lists, such as `push`, indexing and iterators, and of bit lists, such as union
  and intersection.
- serde, and a `no_std` build.

### What differs

- The limit `N` is a number and not a type: `VariableList<u64, 16>`, and not `VariableList<u64, U16>`.
- `Encode` and `Decode` need an `impl Meaning` for your type, and `TreeHash` needs `Rooted` too. Both may be empty:
  then nothing is claimed of the type. That is how a program without proofs uses the library.
- The error is `Fault`, which has the names of the faults that ethereum/ssz-specs defines, and not `DecodeError`.
- A root is a `[u8; 32]`.
- `u128` has a root. In `tree_hash` 0.12.1 only `U128` has one.
- `Vec<T>` has no root, since the standard needs a list's limit for that.

### Which version of SSZ

The definition is the document in consensus-specs v1.6.0-beta.0. Version 1.7.0 removed it, and SSZ now has a repository
of its own, [ssz-specs](https://github.com/ethereum/ssz-specs), as a program in Python. For the types that are proved
here, the two agree in its 575 test vectors. For progressive lists they don't: the older document puts a subtree on the
right of the rest, and ssz-specs on the left. `merkleize_progressive` follows ssz-specs, and is only tested.

## Use it with an AI model

[`skills/ethereum_ssz-rattle`](skills/ethereum_ssz-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ethereum_ssz-rattle
/plugin install ethereum_ssz-rattle@ethereum_ssz-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ethereum_ssz-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write the SSZ container for this message, with its root, and prove both against the standard.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ssz/src`](ssz/src) | The code. `laws.rt` has the contracts, and `total.rt` is the root of the proved build |
| [`ssz/specs`](ssz/specs) | The standard as a definition, the words of the contracts, and lemmas for callers |
| [`ssz/proofs`](ssz/proofs) | The proofs |
| [`sha256`](sha256) | SHA-256 for the nodes of hash trees, in the same way |
| [`example`](example) | A container with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crates |
| [`tests/vector_test`](tests/vector_test), [`tests/spec_vectors`](tests/spec_vectors) | The programs that replay the cases, on the proved library |
| [`tests/json`](tests/json) | A reader of JSON for these tests. Nothing is proved of its results |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

- **47,770 cases against the Rust crates** `ethereum_ssz` 0.10.4, `tree_hash` 0.12.1 and `ssz_types` 0.14.1. The oracle
  takes 40 random values of each of 170 types, and six changed versions of the bytes of each: cut, longer, with other
  bits, or with an offset that is a little off. Both sides refuse the same 25,492 cases. For the others, both write the
  same bytes and give the same root.
- **2,180 vectors of ethereum/consensus-spec-tests** v1.6.0-alpha.6: those of `ssz_generic` but for 1,932 of progressive
  types and of vectors of length 0.
- **All 575 vectors of ethereum/ssz-specs** v0.2.0: encodings with the kind of each fault, roots, illegal types,
  generalized indices, single and multiple Merkle proofs, and JSON. `tests/spec_vectors` reads the types as data, and
  uses the library's functions on offsets, bits, trees and branches. Unions, multiproofs and progressive containers are
  in that program and not in the library.
- **Nine unit tests** with `cargo test`, for the table of zero roots, for trees that change, for single bits and for
  SHA-256. They run on Cargo's build.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `bool` writes true as 0
- `bool` reads 2 as true
- `u64` loses its lowest bit on reading
- an offset is written one too high
- offsets that go back are accepted
- a first offset behind the table is accepted
- a last offset past the end is accepted
- a body runs on over the next one
- a list that just reaches its limit is refused
- each offset of a list forgets those before it
- a list's first offset counts five bytes for each offset
- a list's length leaves out the offsets
- a container's offset forgets the front
- a gap behind a container's front is accepted
- a container's body runs on to the end
- a `VariableList` that is full is refused on reading
- a `FixedVector` with fewer elements is accepted on reading
- a set bit behind a bit vector is accepted
- a bit list's delimiter is one place too low
- a full bit list is refused
- the delimiter stays among the bits
- the root of the deepest zero tree is that of the one above
- a byte of the table of zero roots is wrong
- a tree for a power of two is one too deep
- a tree is padded with zero chunks of the lowest level
- an odd node is joined with a zero chunk at every level
- the last chunk is filled up with ones
- half the length is mixed in
- two bytes of a number's chunk are swapped
- a branch is climbed on the wrong side
- the position isn't halved on the way up
- a longer branch is accepted
- the last byte of two roots isn't compared
- a branch longer than its index is deep gives a root
- a branch holds the node two places on, and not the sibling
- a subtree misses its last leaf
- the root of a `u32` is that of half of it
- a chunk has room for 32 values of `u16`
- a bit list's root has its limit for a length
- a list's root mixes in half its length
- a byte array's tree has a chunk for each 64 bytes
- SHA-256: a digit of a constant is wrong
- SHA-256: a digit of the second block's schedule is wrong
- SHA-256: a turn is by 12
- SHA-256: two nodes are hashed in the wrong order
- SHA-256: the odd node of a level goes to the right
- SHA-256: eight pairs take a pair's right node first

Each was refused with an open goal, or with a proof that failed over a value that the bug changes.

</details>

Seven more bugs are in code whose results aren't proved. The build accepts them, and a test catches each:

- Vectors of ssz-specs: progressive trees join the other way round, `join` keeps the highest bit of the inner index, an
  offset that goes back has the wrong kind of fault, and so has an unaligned first offset.
- Unit tests: a tree that remembers its nodes forgets that its end was cut, a bit can't be cleared, and the lanes of
  Cargo's build add wrongly.

## Benchmarks

The lower the better. `Rust` is `ethereum_ssz` 0.10.4 with `tree_hash` 0.12.1 and `ssz_types` 0.14.1, compiled by rustc
1.97 with LTO. Rattle always uses AVX2, and the last column lets Rust do that too.

| What | This library | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| 16,384 numbers of 64 bits, write | 37.0 µs | 18.1 µs | 17.9 µs |
| read | 7.1 µs | 18.4 µs | 18.5 µs |
| root | 704 µs | 2,402 µs | 2,385 µs |
| 8,192 hashes of 32 bytes, write | 20.5 µs | 19.0 µs | 16.2 µs |
| read | 26.1 µs | 35.2 µs | 35.5 µs |
| root | 1,461 µs | 4,419 µs | 4,316 µs |
| 1,024 lists of 0 to 128 numbers, write | 300 µs | 711 µs | 710 µs |
| read | 177 µs | 117 µs | 117 µs |
| root | 8,371 µs | 11,739 µs | 11,680 µs |
| 1,024 containers of three numbers, write | 3.7 µs | 3.1 µs | 3.2 µs |
| read | 67.5 µs | 3.0 µs | 2.2 µs |
| root | 1,668 µs | 2,261 µs | 2,225 µs |

Roots are faster here because eight pairs of nodes are hashed at once. The Rust crate hashes them one by one, and can
use a processor's instructions for SHA-256. This processor has none, so the comparison may be the other way round on one
that has them. Reading a list of containers is much slower here, since each container puts three lists on the heap to
find its fields.

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others used at the same time, so
small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it from Rust?

Yes, the sources compile with stable Rust and without Rattle. But then no proof covers the program. Cargo also uses
another version of the code that hashes eight pairs at once, in `sha256/src/lanes.rs`, which only `cargo test` checks.

### What is not covered if my container has no `Meaning`?

The contracts of its fields still hold. But nothing is claimed of the container, nor of a list of it. It still can't
panic or read out of bounds.

### Why does the standard's limit of 2^32 bytes matter?

An offset has 32 bits, so the standard doesn't allow longer encodings. `ssz_append` has no way to refuse a value. It
then writes wrong offsets, and the contract promises nothing for this case.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `laws.rt` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //ssz:ssz.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/ethereum_ssz-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

ethereum_ssz-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

**The code comes from
[eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle/tree/662f654fcafd02ec31337723d4696c64a150d649)**, a
consensus client library in Rattle by the same author, at commit `662f654`.

| Files | Compared with eth-cl-rattle |
|:--|:--|
| `ssz/src/fault.rs`, `ssz/src/tree.rs`, `tests/json`, `tests/spec_vectors` | Unchanged, but for copyright lines, `use` lines and small edits that they needed |
| `ssz/src/merkle.rs`, `proof.rs`, `offsets.rs`, `bits.rs`, `parts.rs`, `tests.rs` | From `crates/ssz` and `crates/ssz_read`, changed: behind traits with contracts, and with loops that are easier to prove |
| `sha256/src` | From `crates/hashes`, changed: written once for one word and for eight side by side. The definition of SHA-256 comes from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) |
| All others | New: all contracts, definitions and proofs of results, the traits for values and their roots, the example, the tests against the Rust crates, the benchmarks, the pages |

The interface follows [`ethereum_ssz`](https://github.com/sigp/ethereum_ssz),
[`tree_hash`](https://github.com/sigp/tree_hash) and [`ssz_types`](https://github.com/sigp/ssz_types) by Sigma Prime,
which are under the Apache License 2.0. The definition follows Ethereum's
[consensus-specs](https://github.com/ethereum/consensus-specs), which are in the public domain (CC0). None of their
authors has a part in this library. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
