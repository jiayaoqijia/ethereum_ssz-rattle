#!/usr/bin/env python3
# Copyright 2026 The ethereum_ssz-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Turns the ssz_generic vectors of ethereum/consensus-spec-tests into the lines that vector_test reads.

usage: python3 -I tests/convert.py FOLDER/tests/general/phase0/ssz_generic > tests/vectors/generic.txt

Vectors of progressive types are left out, and so are those of types that SSZ doesn't have, such as vectors of length 0.
"""
import os
import re
import sys

HANDLERS = ["basic_vector", "bitlist", "bitvector", "boolean", "containers", "uints"]


def unpack(data):
    """Decodes a raw Snappy block."""
    size = shift = at = 0
    while True:
        byte = data[at]
        at += 1
        size |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            break
    out = bytearray()
    while at < len(data):
        tag = data[at]
        at += 1
        kind = tag & 3
        if kind == 0:
            length = tag >> 2
            if length >= 60:
                more = length - 59
                length = int.from_bytes(data[at:at + more], "little")
                at += more
            length += 1
            out += data[at:at + length]
            at += length
            continue
        if kind == 1:
            length, back = (tag >> 2 & 7) + 4, tag >> 5 << 8 | data[at]
            at += 1
        else:
            width = 2 if kind == 2 else 4
            length, back = (tag >> 2) + 1, int.from_bytes(data[at:at + width], "little")
            at += width
        for _ in range(length):
            out.append(out[-back])
    if len(out) != size:
        raise ValueError("bad Snappy block")
    return bytes(out)


def type_of(handler, case):
    parts = case.split("_")
    if handler == "basic_vector":
        name = "_".join(parts[:3])
    elif handler in ("bitvector", "bitlist"):
        # The limit doesn't matter to a list with no delimiter.
        name = "_".join([parts[0], parts[1] if parts[1].isdigit() else "8"])
    elif handler == "uints":
        name = "_".join(parts[:2])
    elif handler == "boolean":
        name = "boolean"
    else:
        name = parts[0]
    return None if name.endswith("_0") or name.startswith("Progressive") else name


def main():
    left_out = 0
    for handler in sorted(os.listdir(sys.argv[1])):
        for verdict in ("valid", "invalid"):
            folder = os.path.join(sys.argv[1], handler, verdict)
            for case in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
                name = type_of(handler, case) if handler in HANDLERS else None
                if name is None:
                    left_out += 1
                    continue
                with open(os.path.join(folder, case, "serialized.ssz_snappy"), "rb") as file:
                    data = unpack(file.read()).hex() or "-"
                if verdict == "invalid":
                    print(name, data, "err")
                    continue
                with open(os.path.join(folder, case, "meta.yaml")) as file:
                    root = re.search("0x([0-9a-f]{64})", file.read()).group(1)
                print(name, data, "ok", root)
    print(f"{left_out} vectors left out", file=sys.stderr)


main()
