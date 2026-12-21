---
name: ethereum_ssz-rattle
description: "Use ethereum_ssz-rattle, Ethereum's Simple Serialize (SSZ) with hash tree roots and Merkle proofs, proved for Rattle. Use when Rattle code (.rt files, or .rs files in its Rust dialect) reads or writes SSZ bytes, computes hash_tree_root, makes or checks a Merkle branch, defines an SSZ container, uses names such as VariableList, BitList, Encode, Decode or TreeHash, when porting Rust code that uses the crates ethereum_ssz, ssz_types or tree_hash, or when a proof has to say what such bytes or roots are."
license: GPL-3.0-only
---

# ethereum_ssz-rattle

SSZ with names from the Rust crates `ethereum_ssz` 0.10.4, `ssz_types` 0.14.1 and `tree_hash` 0.12.1. Its contracts are
proved from the standard's document, so your proofs can build on them.

Tested and not proved: progressive lists (EIP-7916), `tree::Tree`, `get` and `set` of bits, and which `Fault` a refusal
gives. Missing: derive macros, unions, tuples and `Option`.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ethereum_ssz-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/ethereum_ssz-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "ethereum_ssz_rattle")
   local_path_override(module_name = "ethereum_ssz_rattle", path = "../ethereum_ssz-rattle")
   ```

3. Add `"@ethereum_ssz_rattle//ssz"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

## Call it

```rattle
use ssz::{Decode, Encode, Fault, TreeHash, VariableList, branch_of, is_valid_branch, merkleize};

fn short() -> Result<(), Fault> {
    let message = VariableList::<u64, 16>::new(vec![1, 2, 3])?;
    let bytes = message.as_ssz_bytes();
    let again = VariableList::<u64, 16>::from_ssz_bytes(&bytes)?;
    assert!(again.as_slice() == [1, 2, 3] && again.tree_hash_root() == message.tree_hash_root());

    // Four leaves of a tree, its root, and a proof that the last leaf is in it
    let leaves = [message.tree_hash_root(), [1; 32], [2; 32], [3; 32]];
    let root = merkleize(&leaves, 4);
    let branch = branch_of(&leaves, 2, 3);
    assert!(is_valid_branch(&leaves[3], &branch, 2, 3, &root));
    Ok(())
}
```

- **The traits have to be in scope**: `Encode`, `Decode` and `TreeHash`.
- `N` is a number: `VariableList<u64, 16>`, and not `U16`. `Vec<T>` is a list without a limit, and has no root.
- A `uint256` is a `[u8; 32]`, the lowest byte first. A root is a `[u8; 32]`.
- **Encodings of 2^32 bytes or more** get wrong offsets, and nothing reports it.
- `is_valid_branch(leaf, branch, depth, position, root)` counts leaves from 0. A generalized index is
  `2^depth + position`, for `proof::root_from_branch`.

## A container of your own

Copy [`example`](../../example), which every build of the library checks: `Signed<T>` with a number, a message of
variable size and a signature. It needs these impls:

| Impl | Content |
|:--|:--|
| `Meaning` | What the encoding is, for proofs. `impl Meaning for T {}` claims nothing |
| `Rooted` | What the root is. It may be empty too |
| `Encode` | `SszEncoder::container(buf, FRONT)`, one `append` for each field, `finalize` |
| `Decode` | One `AddKind::<T>::add_kind` for each field, `build`, one `next_field` for each field |
| `TreeHash` | `Merkle::merkleize` of the fields' roots, with their number as the limit. `is_basic` is false |

- **`FRONT` counts 4 bytes for each field of variable size**, and its full size for each other one.
- The container is of fixed size only if all fields are. Then `ssz_fixed_len` is their sum, and else it is 4.
- Without proofs, `register_type::<T>()` and `decode_next()` do the same as `add_kind` and `next_field`, with
  the names of the Rust crate. They have no contract.
- In a `.rt` file, generic impls need `T: Drop`.
- `container!` in [`tests/vector_test/src/containers.rs`](../../tests/vector_test/src/containers.rs) is a macro that
  writes all of this for a container without proofs.

## Prove with it

The contracts are in `ssz/src/laws.rt`. **Call methods of traits in code that you prove**: `Merkle::merkleize`,
`Merkle::is_valid_branch`, `Reader::split_offset`. The free functions with the same names have no contract, and neither
have `VariableList::new` and the other functions outside of traits.

`Rattle.ssz.specs` has the words of the standard:

| Word | Meaning |
|:--|:--|
| `little n x` | The number `x` in `n` bytes |
| `serialize [ Fixed a, Variable b ]` | A container, a vector or a list, from the serializations of its parts |
| `merkleize depth chunks`, `IsRoot limit chunks root` | The root of padded chunks |
| `IsBytesRoot limit bytes root` | The root of bytes that are packed first |
| `mix_in_length root n` | A list's root, from that of its elements |
| `climb leaf branch index` | The root that a branch leads to |

| After | The fact is |
|:--|:--|
| `value.as_ssz_bytes()` | If `value` is valid and its serialization shorter than 2^32 bytes, `result` is that |
| `T::from_ssz_bytes(bytes)` | From `result ≡ Ok value`: `value` is valid, and `bytes.now` is its serialization |
| `value.tree_hash_root()` | `T-Rooted.has_root value.now result`, with the same two conditions |
| `Merkle::is_valid_branch(..)` | From `result ≡ true`: `climb leaf.now branch.now position ≡ root.now` |

`Rattle.ssz.specs.Lemmas.Slots` has `sound` and `complete`, which say that cutting a serialization into its parts and
writing it are inverse to each other, and `each_byte`, which they need. `Rattle.ssz.specs.Lemmas.Binding` shows that a
root fixes the leaf of a branch, unless SHA-256 has a collision.
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses the first three.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- An empty `Meaning` makes all contracts about that type say nothing. Tell the user if you leave one empty.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
