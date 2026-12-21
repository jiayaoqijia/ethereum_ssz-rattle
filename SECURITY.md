# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/ethereum_ssz-rattle/security/advisories/new), and not in a public issue. Say
which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array, and any input that makes
  the library panic or run forever.
- Bytes that are accepted and aren't the serialization of a value, or a serialization that is refused.
- A wrong root, or a Merkle branch that is accepted and doesn't lead to the root.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The proofs say nothing about time, memory use or timing attacks.
- A value whose encoding would have 2^32 bytes or more is written with wrong offsets.
- A program can end because it has no stack or heap left. A small input can't cause that by itself, since a list never
  gets more elements than the input has bytes.

[RustSec](https://rustsec.org) lists no advisory for the Rust crates `ethereum_ssz`, `tree_hash` and `ssz_types` (looked
up on 2026-12-21).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
