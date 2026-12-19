#!/usr/bin/env python3
"""The census of production uses of a conic's centre as a datum, taken by clippy.

Reads cargo's JSON diagnostics on stdin, from

    cargo clippy <scope> --all-targets --all-features --message-format=json \
        -- -D warnings --force-warn clippy::disallowed_methods

`--force-warn` reports every use of a door `clippy.toml` lists whatever
attribute sits over it (an allow, an expect, a group, a retired name, a
module mounted by path), so no spelling of an attribute hides a use.

THE CENTRE'S DOORS: `geom::Centre`'s two doors (`axis_line`,
`coordinates`) hand out a conic's centre as a datum, and their callers
are a closed list (Ev, PR 7523): a reporter into a centre-form format, or
a mint of a new entity's datum. Their production uses are held per file
(`scripts/gates/conic-centre-datum.counts`), at pins that only fall
(`scripts/gates/conic-centre-reads.sh` holds each against the merge
base's): a new caller is red here, and its pin raised to pass is red
there. Only diagnostics naming one of the two doors are read; every
other path `clippy.toml` lists is another check's.

The other conic-centre doors and the frame mints are not counted here:
each production use carries `#[expect(clippy::disallowed_methods, reason
= "...")]`, which the lint job's unforced gating clippy reds where it is
missing or stale (`scripts/gates/README.md`, "What a census compares the
tree against": the attribute is the site's marker).

WHICH USES ARE PRODUCTION: under `--all-targets` cargo checks a library
or a binary twice, once as itself and once as its test harness. A use in
production code is reported by both; one under `#[cfg(test)]` by the
harness only; one in `tests/`, `examples/` or `benches/` by a target of
another kind. So a production use is a span reported at least twice by
a `lib` or `bin` target.

WHICH FILES ARE HELD: those of the packages this run selected (a scoped
run selects some crates only), known by the test harness among a
package's artifacts; a pin of a crate checked only as a dependency, or
not at all, is not read. The conic's own module is not counted.

`--check` compares the census with its pins and exits 1 where they
differ; `--write` rewrites the pins from the census (every package must
have been checked); `--selftest` runs the comparison on planted
diagnostics.
"""
import collections
import json
import pathlib
import sys

HOME = "crates/geom/src/curves/conic.rs"
LINT = "clippy::disallowed_methods"
# The doors of a conic's centre as a datum: the only paths this census reads.
CENTRE_DOORS = ("`geom::Centre::axis_line`", "`geom::Centre::coordinates`")
CENTRE_PINS = "scripts/gates/conic-centre-datum.counts"
CENTRE_HEADER = (
    "# Production uses of a conic's centre as a datum (geom::Centre's doors)\n"
    "# per file, as clippy reports them (scripts/conic_centre_census.py). The\n"
    "# callers are a closed list: a reporter into a centre-form format, or a\n"
    "# mint of a new entity's datum; no decision reads the centre. A pin\n"
    "# only falls.\n"
)
CENTRE_WHAT = "production use(s) of a conic's centre as a datum (geom::Centre's doors)"


def census(lines):
    """(centre-door uses per file, crate directories checked) from cargo's
    JSON lines."""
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
        # A package this run selected has a test harness among its
        # artifacts; one checked only as another's dependency has not,
        # and its uses are reported once or not at all.
        selected = msg.get("reason") == "compiler-artifact" and msg.get("profile", {}).get("test")
        if selected and "/crates/" in manifest:
            crates.add("crates/" + manifest.split("/crates/")[1].split("/")[0] + "/")
        if msg.get("reason") != "compiler-message":
            continue
        diag = msg["message"]
        if (diag.get("code") or {}).get("code") != LINT:
            continue
        if not any(d in diag.get("message", "") for d in CENTRE_DOORS):
            continue
        kind = msg["target"]["kind"][0]
        if kind not in ("lib", "bin", "rlib", "cdylib", "proc-macro"):
            continue
        for span in diag["spans"]:
            if span["is_primary"]:
                seen[(span["file_name"], span["line_start"], span["column_start"])] += 1
    out = collections.Counter()
    for (file, _, _), times in seen.items():
        if times >= 2 and file != HOME and file.startswith("crates/"):
            out[file] += 1
    return out, crates


def read_pins(path):
    pins = {}
    for line in pathlib.Path(path).read_text().splitlines():
        if line and not line.startswith("#"):
            file, count = line.rsplit(" ", 1)
            pins[file] = int(count)
    return pins


def compare(uses, crates, pins):
    """The lines that say where the census and the pins differ. A file is
    held where its crate was checked."""
    out = []
    for key in sorted(set(uses) | set(pins)):
        if not any(key.startswith(c) for c in crates):
            continue
        got, want = uses.get(key, 0), pins.get(key, 0)
        if got != want:
            out.append(f"{key}: {got} {CENTRE_WHAT}, pinned at {want}")
    return out


def selftest():
    def message(file, line, kind, text="use of a disallowed method `geom::Centre::axis_line`"):
        return json.dumps({
            "reason": "compiler-message",
            "manifest_path": "/r/crates/geom/Cargo.toml",
            "target": {"kind": [kind]},
            "message": {"code": {"code": LINT}, "message": text, "spans": [
                {"is_primary": True, "file_name": file, "line_start": line, "column_start": 5}]},
        })

    def twice(file, line, text="use of a disallowed method `geom::Centre::axis_line`"):
        return [message(file, line, "lib", text)] * 2

    harness = json.dumps({"reason": "compiler-artifact", "manifest_path": "/r/crates/geom/Cargo.toml", "profile": {"test": True}})
    reporter = twice("crates/geom/src/c.rs", 12)
    clean = [
        harness,
        *reporter,
        message("crates/geom/src/c.rs", 90, "lib"),
        *[message("crates/geom/tests/t.rs", 4, "test")] * 2,
        *twice(HOME, 7),
    ]
    pins = {"crates/geom/src/c.rs": 1, "crates/topo/src/unchecked.rs": 4}
    cases = [
        ("a clean census, a test-only use, the home module and an unchecked crate's pin", clean, False),
        ("a new caller of the centre's doors", [*clean, *twice("crates/geom/src/c.rs", 30)], True),
        ("a caller in a file with no pin", [*clean, *twice("crates/geom/src/d.rs", 3, "use of a disallowed method `geom::Centre::coordinates`")], True),
        ("a pinned caller that has gone", [x for x in clean if x not in reporter], True),
        ("another listed path is another check's", [*clean, *twice("crates/geom/src/c.rs", 40, "use of a disallowed method `geom::Circle::frame`")], False),
        ("a frame mint is another check's", [*clean, *twice("crates/geom/src/e.rs", 2, "use of a disallowed method `geom::Frame::new`")], False),
    ]
    for name, lines, red in cases:
        uses, crates = census(lines)
        if bool(compare(uses, crates, pins)) != red:
            print(f"conic_centre_census selftest: {name}: expected {'red' if red else 'green'}", file=sys.stderr)
            return 1
    print("conic_centre_census selftest OK: passes a clean census with a test-only use, the home module and an unchecked crate's pin, and another listed path or a frame mint; fires on a new caller of the centre's doors, a caller in an unpinned file and a pinned caller that has gone")
    return 0


def main(argv):
    if "--selftest" in argv:
        return selftest()
    pins_path = argv[argv.index("--centre-pins") + 1] if "--centre-pins" in argv else CENTRE_PINS
    uses, crates = census(sys.stdin)
    if not crates:
        print("conic_centre_census: no package in the diagnostics read, so nothing was counted, which is not a pass", file=sys.stderr)
        return 1
    if "--write" in argv:
        body = "".join(f"{f} {n}\n" for f, n in sorted(uses.items()))
        pathlib.Path(pins_path).write_text(CENTRE_HEADER + body)
        print(f"conic_centre_census: wrote {sum(uses.values())} uses of the centre's doors in {len(uses)} files")
        return 0
    bad = compare(uses, crates, read_pins(pins_path))
    for line in bad:
        print(line)
    if bad:
        print("ERROR: a conic's centre is read as a datum (geom::Centre's doors) in production where its pins do not hold it (above): its callers are a closed list, a reporter into a centre-form format or a mint of a new entity's datum, and no decision reads it; lower the pin of a use that has gone", file=sys.stderr)
        return 1
    print(f"conic_centre_census OK: {sum(uses.values())} production uses of the centre's doors, each file at its pin ({len(crates)} crates checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
