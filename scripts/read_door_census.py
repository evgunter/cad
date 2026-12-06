#!/usr/bin/env python3
"""The census of production uses of a box value's value channel, taken by clippy.

`geom_core::Sym::value` hands out the lane scalar a `Sym` carries: at
`Sym<Interval>` the value's own interval over the parameter box, without
its expression. A margin decided on it is read at the value alone, past
the read door (ERROR-DESIGN E12; `crates/geom-core/src/sym/read.rs`), so
every production use is held here per file, at its pin, with its reason
at an `#[expect(clippy::disallowed_methods, reason = ...)]` on its
function.

Reads cargo's JSON diagnostics on stdin, from the lint job's

    cargo clippy <scope> --all-targets --all-features --message-format=json \
        -- -D warnings --force-warn clippy::disallowed_methods

which `scripts/conic_centre_census.py` reads too; the two read apart by
the door each message names. A production use is a span a `lib` or `bin`
target reports at least twice (once as itself, once as its test
harness); one under `#[cfg(test)]` is reported by the harness only.

`--check` compares the census with its pins and exits 1 where they
differ; `--write` rewrites the pins; `--selftest` runs the comparison on
planted diagnostics.
"""
import collections
import json
import pathlib
import sys

LINT = "clippy::disallowed_methods"
DOOR = "`geom_core::Sym::value`"
PINS = "scripts/gates/read-door-value-reads.counts"
HEADER = (
    "# Production uses of `geom_core::Sym::value` per file, as clippy reports\n"
    "# them (scripts/read_door_census.py): a box value's interval taken out\n"
    "# without its expression. None may decide a margin; each says why at its\n"
    "# function's #[expect]. A pin only falls; a new use is red.\n"
)


def census(lines):
    """(uses per file, crate directories checked) from cargo's JSON lines."""
    seen = collections.Counter()
    crates = set()
    for line in lines:
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        manifest = msg.get("manifest_path", "")
        selected = msg.get("reason") == "compiler-artifact" and msg.get("profile", {}).get("test")
        if selected and "/crates/" in manifest:
            crates.add("crates/" + manifest.split("/crates/")[1].split("/")[0] + "/")
        if msg.get("reason") != "compiler-message":
            continue
        diag = msg["message"]
        if (diag.get("code") or {}).get("code") != LINT or DOOR not in diag.get("message", ""):
            continue
        if msg["target"]["kind"][0] not in ("lib", "bin", "rlib", "cdylib", "proc-macro"):
            continue
        for span in diag["spans"]:
            if span["is_primary"]:
                seen[(span["file_name"], span["line_start"], span["column_start"])] += 1
    uses = collections.Counter()
    for (file, _, _), times in seen.items():
        if times >= 2 and file.startswith("crates/"):
            uses[file] += 1
    return uses, crates


def read_pins(path):
    pins = {}
    for line in pathlib.Path(path).read_text().splitlines():
        if line and not line.startswith("#"):
            file, count = line.rsplit(" ", 1)
            pins[file] = int(count)
    return pins


def compare(uses, crates, pins):
    out = []
    for key in sorted(set(uses) | set(pins)):
        if not any(key.startswith(c) for c in crates):
            continue
        got, want = uses.get(key, 0), pins.get(key, 0)
        if got != want:
            out.append(f"{key}: {got} production use(s) of {DOOR}, pinned at {want}")
    return out


def selftest():
    def message(file, line, kind, door=DOOR):
        return json.dumps({
            "reason": "compiler-message",
            "manifest_path": "/r/crates/editor-core/Cargo.toml",
            "target": {"kind": [kind]},
            "message": {"code": {"code": LINT}, "message": f"use of a disallowed method {door}", "spans": [
                {"is_primary": True, "file_name": file, "line_start": line, "column_start": 5}]},
        })

    def twice(file, line):
        return [message(file, line, "lib")] * 2

    harness = json.dumps({"reason": "compiler-artifact", "manifest_path": "/r/crates/editor-core/Cargo.toml", "profile": {"test": True}})
    clean = [
        harness,
        *twice("crates/editor-core/src/a.rs", 3),
        message("crates/editor-core/src/a.rs", 90, "lib"),
        *[message("crates/editor-core/tests/t.rs", 4, "test")] * 2,
        *[message("crates/editor-core/src/a.rs", 7, "lib", "`geom::Circle::frame`")] * 2,
    ]
    pins = {"crates/editor-core/src/a.rs": 1, "crates/topo/src/unchecked.rs": 4}
    cases = [
        ("a clean census, a test-only use, another door's read and an unchecked crate's pin", clean, False),
        ("a new production use", [*clean, *twice("crates/editor-core/src/a.rs", 40)], True),
        ("a use in a file with no pin", [*clean, *twice("crates/editor-core/src/b.rs", 1)], True),
        ("a pinned use that has gone", [clean[0], *clean[3:]], True),
    ]
    for name, lines, red in cases:
        uses, crates = census(lines)
        if bool(compare(uses, crates, pins)) != red:
            print(f"read_door_census selftest: {name}: expected {'red' if red else 'green'}", file=sys.stderr)
            return 1
    print("read_door_census selftest OK: passes a clean census with a test-only use, another door's read and an unchecked crate's pin; fires on a new production use, a use in an unpinned file and a pinned use that has gone")
    return 0


def main(argv):
    if "--selftest" in argv:
        return selftest()
    pins_path = argv[argv.index("--pins") + 1] if "--pins" in argv else PINS
    uses, crates = census(sys.stdin)
    if not crates:
        print("read_door_census: no package in the diagnostics read, so nothing was counted, which is not a pass", file=sys.stderr)
        return 1
    if "--write" in argv:
        body = "".join(f"{f} {n}\n" for f, n in sorted(uses.items()))
        pathlib.Path(pins_path).write_text(HEADER + body)
        print(f"read_door_census: wrote {sum(uses.values())} uses in {len(uses)} files")
        return 0
    bad = compare(uses, crates, read_pins(pins_path))
    for line in bad:
        print(line)
    if bad:
        print(f"ERROR: {DOOR} is used in production where the pins do not hold it (above): a box value's sign is read through the read door (crates/geom-core/src/sym/read.rs), its enclosure through `Sym::enclosure_over_the_box`; lower the pin of a use that has gone", file=sys.stderr)
        return 1
    print(f"read_door_census OK: {sum(uses.values())} production uses of {DOOR} in {len(uses)} files, each at its pin ({len(crates)} crates checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
