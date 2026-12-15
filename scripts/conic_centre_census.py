#!/usr/bin/env python3
"""The census of production reads of a conic's centre doors, taken by clippy.

Reads cargo's JSON diagnostics on stdin, from

    cargo clippy <scope> --all-targets --all-features --message-format=json \
        -- -D warnings --force-warn clippy::disallowed_methods

`--force-warn` reports every use of a door `clippy.toml` lists whatever
attribute sits over it (an allow, an expect, a group, a retired name, a
module mounted by path), so no spelling of an attribute hides a read.

WHICH READS ARE PRODUCTION: under `--all-targets` cargo checks a library
or a binary twice, once as itself and once as its test harness. A read
in production code is reported by both; one under `#[cfg(test)]` by the
harness only; one in `tests/`, `examples/` or `benches/` by a target of
another kind. So a production read is a span reported at least twice by
a `lib` or `bin` target. (Measured equal, span for span, to the census
of `--lib --bins` alone, which is a second build.)

WHICH FILES ARE HELD: those of the packages this run selected (a scoped
run selects some crates only), known by the test harness among a
package's artifacts; a pin of a crate checked only as a dependency, or
not at all, is not read. The conic's own module is not counted.

THE FRAME MINTS: `clippy.toml` also disallows the frame mints that
square raw directions with no decision. Each library root denies the
lint outside tests, but a function-level `#[expect]` written for a
centre read silences a mint beside it too. So their production uses are
held as well, apart from the centre reads, per file and per mint
(`scripts/gates/frame-mint-doors.counts`): the door bodies that build a
frame from them by design, and the test-support fixtures compiled into
a library. A new use anywhere is red.

THE CENTRE'S DOORS: `geom::Centre`'s two doors (`axis_line`,
`coordinates`) hand out a conic's centre as a datum, and their callers
are a closed list: a reporter into a centre-form format, or a mint of a
new entity's datum. Their production uses are held apart from the reads
above, per file (`scripts/gates/conic-centre-datum.counts`), at pins
that only fall (`scripts/gates/conic-centre-reads.sh` holds each
against the merge base's): a new caller is red here, and its pin raised
to pass is red there.

`--check` compares the three censuses with their pins and exits 1 where they
differ; `--write` rewrites all three pins from the census (every package
must have been checked); `--selftest` runs the comparison on planted
diagnostics.
"""
import collections
import json
import pathlib
import re
import sys

HOME = "crates/geom/src/curves/conic.rs"
LINT = "clippy::disallowed_methods"
# The system-libm entries `clippy.toml` also lists are another census's
# (`scripts/system_libm_census.py`), not reads of a conic's centre.
SYSTEM_LIBM = re.compile(r"`(?:f64|f32|libm)::\w+`")
# The constructors that place points known on a reach `clippy.toml` also
# lists are no reads of a conic's centre: each production call carries its
# `known-point:` reason at the site, which clippy holds.
KNOWN_POINT = re.compile(r"`geom_brep::extent::Reach::of_(?:span|face_region)`")
# The anchor place's slide and door `clippy.toml` also lists are pinned by
# their `#[expect]` reasons (the `Bounds` ledger's `anchor_place` entry), not
# reads of a conic's centre.
ANCHOR_PLACE = ("`geom_brep::surface_anchored_at`", "`geom_brep::AnchorPlace::new`")
# The frame mints `clippy.toml` also disallows. They are not reads of a
# conic's centre; their production uses are held apart, at their own pins
# (the module docs).
FRAME_MINTS = (
    "`geom::Frame::new`",
    "`geom::Curve3::circle`",
    "`geom::Ellipse::anchored`",
    "`geom_core::RigidMotion::squared`",
    "`geom_core::RigidMotion::squared_about`",
)
MINT_PINS = "scripts/gates/frame-mint-doors.counts"
# The doors of a conic's centre as a datum, held apart at their own pins.
CENTRE_DOORS = ("`geom::Centre::axis_line`", "`geom::Centre::coordinates`")
CENTRE_PINS = "scripts/gates/conic-centre-datum.counts"
CENTRE_HEADER = (
    "# Production uses of a conic's centre as a datum (geom::Centre's doors)\n"
    "# per file, as clippy reports them (scripts/conic_centre_census.py). The\n"
    "# callers are a closed list: a reporter into a centre-form format, or a\n"
    "# mint of a new entity's datum; no decision reads the centre. A pin\n"
    "# only falls.\n"
)
MINT_HEADER = (
    "# Production uses of the frame mints clippy.toml disallows, per file and\n"
    "# mint, as clippy reports them (scripts/conic_centre_census.py): the door\n"
    "# bodies that build a frame from them by design, and the test-support\n"
    "# fixtures compiled into a library. A pin only falls; a new use is red.\n"
)
HEADER = (
    "# Production reads of a conic's centre doors per file, as clippy\n"
    "# reports them (scripts/conic_centre_census.py). A pin only falls.\n"
    "# A read that lands from another lane is converted to a reading of the\n"
    "# conic, or pinned here with an `#[expect]` at its function and its site\n"
    "# on a `work/conic/` row, in the PR that finds it.\n"
)


def census(lines):
    """(reads per file, crate directories checked, frame-mint uses per
    `file mint`, centre-door uses per file) from cargo's JSON lines."""
    seen = collections.Counter()
    centre_seen = collections.Counter()
    mint_seen = collections.Counter()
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
        # and its reads are reported once or not at all.
        selected = msg.get("reason") == "compiler-artifact" and msg.get("profile", {}).get("test")
        if selected and "/crates/" in manifest:
            crates.add("crates/" + manifest.split("/crates/")[1].split("/")[0] + "/")
        if msg.get("reason") != "compiler-message":
            continue
        diag = msg["message"]
        if (diag.get("code") or {}).get("code") != LINT:
            continue
        if SYSTEM_LIBM.search(diag.get("message", "")) or KNOWN_POINT.search(diag.get("message", "")):
            continue
        if any(a in diag.get("message", "") for a in ANCHOR_PLACE):
            continue
        kind = msg["target"]["kind"][0]
        if kind not in ("lib", "bin", "rlib", "cdylib", "proc-macro"):
            continue
        mint = next((m for m in FRAME_MINTS if m in diag.get("message", "")), None)
        centre = any(d in diag.get("message", "") for d in CENTRE_DOORS)
        for span in diag["spans"]:
            if span["is_primary"]:
                at = (span["file_name"], span["line_start"], span["column_start"])
                if mint:
                    mint_seen[(*at, mint.strip("`"))] += 1
                elif centre:
                    centre_seen[at] += 1
                else:
                    seen[at] += 1
    def production(spans):
        out = collections.Counter()
        for (file, _, _), times in spans.items():
            if times >= 2 and file != HOME and file.startswith("crates/"):
                out[file] += 1
        return out

    reads, centres = production(seen), production(centre_seen)
    mints = collections.Counter()
    for (file, _, _, mint), times in mint_seen.items():
        if times >= 2 and file.startswith("crates/"):
            mints[f"{file} {mint}"] += 1
    return reads, crates, mints, centres


def read_pins(path):
    pins = {}
    for line in pathlib.Path(path).read_text().splitlines():
        if line and not line.startswith("#"):
            file, count = line.rsplit(" ", 1)
            pins[file] = int(count)
    return pins


def compare(reads, crates, pins, what="production read(s) of a conic's centre doors"):
    """The lines that say where the census and the pins differ. A key is a
    file, or a file and a mint; it is held where its file is."""
    def held(key):
        return any(key.startswith(c) for c in crates)

    out = []
    for key in sorted(set(reads) | set(pins)):
        if not held(key):
            continue
        got, want = reads.get(key, 0), pins.get(key, 0)
        if got != want:
            out.append(f"{key}: {got} {what}, pinned at {want}")
    return out


MINT_WHAT = "production use(s) of a frame mint"
CENTRE_WHAT = "production use(s) of a conic's centre as a datum (geom::Centre's doors)"


def selftest():
    def message(file, line, kind, text="use of a disallowed method `geom::Circle::frame`"):
        return json.dumps({
            "reason": "compiler-message",
            "manifest_path": "/r/crates/geom/Cargo.toml",
            "target": {"kind": [kind]},
            "message": {"code": {"code": LINT}, "message": text, "spans": [
                {"is_primary": True, "file_name": file, "line_start": line, "column_start": 5}]},
        })
    def twice(file, line):
        return [message(file, line, "lib")] * 2
    def mint(file, line):
        return [message(file, line, "lib", "use of a disallowed method `geom::Frame::new`")] * 2
    def centre(file, line):
        return [message(file, line, "lib", "use of a disallowed method `geom::Centre::axis_line`")] * 2

    harness = json.dumps({"reason": "compiler-artifact", "manifest_path": "/r/crates/geom/Cargo.toml", "profile": {"test": True}})
    clean = [
        harness,
        *twice("crates/geom/src/a.rs", 3),
        message("crates/geom/src/a.rs", 90, "lib"),
        *[message("crates/geom/tests/t.rs", 4, "test")] * 2,
        *twice(HOME, 7),
    ]
    pins = {"crates/geom/src/a.rs": 1, "crates/topo/src/unchecked.rs": 4}
    door = mint("crates/geom/src/frame.rs", 9)
    mint_pins = {"crates/geom/src/frame.rs geom::Frame::new": 1}
    clean = [*clean, *door, message("crates/geom/src/b.rs", 60, "lib", "use of a disallowed method `geom::Frame::new`")]
    reporter = centre("crates/geom/src/c.rs", 12)
    centre_pins = {"crates/geom/src/c.rs": 1}
    clean = [*clean, *reporter]
    cases = [
        ("a clean census, a test-only read and a test-only mint, the home module and an unchecked crate's pin", clean, pins, False),
        ("a new production read", [*clean, *twice("crates/geom/src/a.rs", 40)], pins, True),
        ("a read in a file with no pin", [*clean, *twice("crates/geom/src/b.rs", 1)], pins, True),
        ("a pinned read that has gone", [clean[0], *clean[3:]], pins, True),
        ("a new frame mint's use", [*clean, *mint("crates/geom/src/b.rs", 1)], pins, True),
        ("a system-libm call is another census's", [*clean, *[message("crates/geom/src/a.rs", 50, "lib", "use of a disallowed method `f64::hypot`")] * 2], pins, False),
        ("a known-point constructor is no conic read", [*clean, *[message("crates/geom/src/a.rs", 51, "lib", "use of a disallowed method `geom_brep::extent::Reach::of_span`")] * 2], pins, False),
        ("the anchor place's slide is another census's", [*clean, *[message("crates/topo/src/a.rs", 5, "lib", "use of a disallowed method `geom_brep::surface_anchored_at`")] * 2], pins, False),
        ("a conic-centre read under an anchor_place reason is still a read", [*clean, *[message("crates/geom/src/a.rs", 70, "lib", "use of a disallowed method `geom::Circle::frame`\nnote: anchor_place: a reason that names the slide")] * 2], pins, True),
        ("a pinned door body that has gone", [x for x in clean if x not in door], pins, True),
        ("a new caller of the centre's doors", [*clean, *centre("crates/geom/src/c.rs", 30)], pins, True),
        ("a centre's door read where a centre read is pinned", [*clean, *centre("crates/geom/src/a.rs", 31)], pins, True),
        ("a pinned caller of the centre's doors that has gone", [x for x in clean if x not in reporter], pins, True),
    ]
    for name, lines, pins_, red in cases:
        reads, crates, mints, centres = census(lines)
        bad = (
            compare(reads, crates, pins_)
            + compare(mints, crates, mint_pins, MINT_WHAT)
            + compare(centres, crates, centre_pins, CENTRE_WHAT)
        )
        if bool(bad) != red:
            print(f"conic_centre_census selftest: {name}: expected {'red' if red else 'green'}", file=sys.stderr)
            return 1
    print("conic_centre_census selftest OK: passes a clean census with a test-only read and a test-only mint, the home module and an unchecked crate's pin; passes a known-point constructor's call; fires on a new production read, a read in an unpinned file, a pinned read that has gone, a new frame mint's use and a pinned door body that has gone")
    print("conic_centre_census selftest OK: passes a clean census with a test-only read and a test-only mint, the home module and an unchecked crate's pin; fires on a new production read, a conic-centre read whose note names an anchor_place reason, a read in an unpinned file, a pinned read that has gone, a new frame mint's use, a pinned door body that has gone, a new caller of the centre's doors (in a file with a centre-read pin too) and a pinned caller of them that has gone")
    return 0


def main(argv):
    if "--selftest" in argv:
        return selftest()
    pins_path = argv[argv.index("--pins") + 1] if "--pins" in argv else "scripts/gates/conic-centre-reads.counts"
    mint_pins_path = argv[argv.index("--mint-pins") + 1] if "--mint-pins" in argv else MINT_PINS
    centre_pins_path = argv[argv.index("--centre-pins") + 1] if "--centre-pins" in argv else CENTRE_PINS
    reads, crates, mints, centres = census(sys.stdin)
    if not crates:
        print("conic_centre_census: no package in the diagnostics read, so nothing was counted, which is not a pass", file=sys.stderr)
        return 1
    if "--write" in argv:
        body = "".join(f"{f} {n}\n" for f, n in sorted(reads.items()))
        pathlib.Path(pins_path).write_text(HEADER + body)
        mint_body = "".join(f"{k} {n}\n" for k, n in sorted(mints.items()))
        pathlib.Path(mint_pins_path).write_text(MINT_HEADER + mint_body)
        centre_body = "".join(f"{f} {n}\n" for f, n in sorted(centres.items()))
        pathlib.Path(centre_pins_path).write_text(CENTRE_HEADER + centre_body)
        print(f"conic_centre_census: wrote {sum(reads.values())} reads in {len(reads)} files, {sum(mints.values())} frame-mint uses, and {sum(centres.values())} uses of the centre's doors")
        return 0
    bad = compare(reads, crates, read_pins(pins_path))
    mint_bad = compare(mints, crates, read_pins(mint_pins_path), MINT_WHAT)
    centre_bad = compare(centres, crates, read_pins(centre_pins_path), CENTRE_WHAT)
    for line in centre_bad:
        print(line)
    if centre_bad:
        print("ERROR: a conic's centre is read as a datum (geom::Centre's doors) in production where its pins do not hold it (above): its callers are a closed list, a reporter into a centre-form format or a mint of a new entity's datum, and no decision reads it; lower the pin of a use that has gone", file=sys.stderr)
    for line in mint_bad:
        print(line)
    if mint_bad:
        print("ERROR: a frame mint is used in production where its pins do not hold it (above): decide the frame (RigidMotion::from_axis_and_reference, from_aim_and_reference) or state it about a held axis (RigidMotion::squared_about_stated), and lower the pin of a use that has gone", file=sys.stderr)
    for line in bad:
        print(line)
    if bad or mint_bad or centre_bad:
        if not bad:
            return 1
        print("ERROR: a conic's centre door is read in production where the pins do not hold it (above): read where the conic is through its readings (crates/geom/src/curves/conic.rs), and lower the pin of a read that has gone", file=sys.stderr)
        return 1
    print(f"conic_centre_census OK: {sum(reads.values())} production reads of a conic's centre doors in {len(reads)} files, each at its pin, {sum(mints.values())} frame-mint uses and {sum(centres.values())} uses of the centre's doors at theirs ({len(crates)} crates checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
