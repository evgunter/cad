#!/usr/bin/env python3
"""Rewrite a .pncad file's old revolves so that this build can read it.

A revolve used to hold its axis as a point and a heading of its own
(`axis_through`, `axis_heading`). It now reads one line of its profile
(`axis`). A file written before that refuses to open. This script writes
each such revolve as the profile's own x axis, slid by the old point and
turned by the old heading, which is the same line to the last bit, and
leaves every other number in the file as it was written.

    python3 scripts/revolve_axis_lines.py old.pncad new.pncad

The file keeps its document id. Its content changes, so a document that
pins this one at a version has to be updated to the converted file.

This is no part of the product, and nothing in `crates/` knows of it.
Delete it once nobody has a file from before the change.
"""

import hashlib
import json
import re
import sys


class Number(str):
    """A number as the file spells it, so that writing it back changes nothing."""


def written(value, indent=0):
    """`value` as a .pncad file writes it."""
    pad, end = "  " * (indent + 1), "  " * indent
    if isinstance(value, Number):
        return str(value)
    if isinstance(value, dict):
        rows = [f"{pad}{json.dumps(k, ensure_ascii=False)}: {written(v, indent + 1)}" for k, v in value.items()]
        return "{\n" + ",\n".join(rows) + f"\n{end}}}" if rows else "{}"
    if isinstance(value, list):
        rows = [pad + written(v, indent + 1) for v in value]
        return "[\n" + ",\n".join(rows) + f"\n{end}]" if rows else "[]"
    return json.dumps(value, ensure_ascii=False)


def mint_line(mint, line):
    """The id the document's mint gives a variable holding `line`, minted
    as an edit mints one (`crates/editor-core/src/mint.rs`)."""
    held = {"DeclareAnonymous": {"kind": "Axis2", "held": {"Pose2": line}}}
    statement = json.dumps(held, separators=(",", ":"), ensure_ascii=False).encode()
    edited = hashlib.sha256(b"mint/edit\0" + bytes.fromhex(mint["chain"]) + statement).digest()
    chain = hashlib.sha256(b"mint/var\0" + edited).digest()
    var = f"{len(mint['log']) + 1}:{chain[:8].hex()}"
    mint["chain"] = chain.hex()
    mint["log"].append({"var": var})
    return var


def convert(text):
    """The converted text, and how many revolves were rewritten."""
    head, brace, body = text.partition("{")
    file = json.loads(brace + body, parse_float=Number, parse_int=Number)
    tail = re.search(r"\s*\Z", text).group()
    if head + written(file) + tail != text:
        raise ValueError("the file is not laid out as the app writes one, so it would not come back unchanged")
    snapshot, count = file["snapshot"], 0
    for node in snapshot["nodes"].values():
        revolve = node.get("Revolve") if isinstance(node, dict) else None
        if revolve is None or "axis_through" not in revolve:
            continue
        line = {"Moved": {"axis": "X", "slides": revolve["axis_through"], "spin": revolve["axis_heading"]}}
        var = mint_line(snapshot["mint"], line)
        snapshot["vars"][var] = {"kind": "Axis2", "def": {"Pose2": line}}
        node["Revolve"] = {"profile": revolve["profile"], "axis": var, "angle": revolve["angle"]}
        count += 1
    return head + written(file) + tail, count


def main():
    if len(sys.argv) != 3:
        sys.exit("usage: revolve_axis_lines.py old.pncad new.pncad")
    old, new = sys.argv[1:]
    try:
        with open(old, encoding="utf-8", newline="") as f:
            converted, count = convert(f.read())
    except OSError as fault:
        sys.exit(f"cannot read {old}: {fault.strerror}")
    except (ValueError, KeyError, TypeError, AttributeError):
        sys.exit(f"{old} is not a .pncad file laid out as the app writes one, so nothing was written")
    if count == 0:
        sys.exit(f"{old} holds no revolve written the old way, so nothing was written")
    try:
        with open(new, "x", encoding="utf-8", newline="") as f:
            f.write(converted)
    except FileExistsError:
        sys.exit(f"{new} exists already, so nothing was written")
    except OSError as fault:
        sys.exit(f"cannot write {new}: {fault.strerror}")
    print(f"{new}: {count} revolve{'' if count == 1 else 's'} rewritten")


if __name__ == "__main__":
    main()
