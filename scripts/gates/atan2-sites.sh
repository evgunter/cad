#!/usr/bin/env bash
# atan2-sites.sh — every `.atan2(` in production code outside the angle
# home carries a marker at its site, `// atan2: CLASS — WHY`, naming its
# class. The census rule (`scripts/gates/README.md`): a site the doors
# do not serve says why where it stands, not in a stored table.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`work/onecopy/an-angle-read-clear-of-its-cut-is-spelled-five-ways-and-angle-of-by-hand.md`,
# "Decided"). An angle read off the geometry has its doors in `geom`:
# `Azimuth::principal`/`principal_in` (a window's read), `Azimuth::near`
# (a stated reference's copy), `geom::separation` (the distance round
# the turn), `Conic::azimuth` and `Curve3::azimuth` (a point's direction
# on a carrier), and a held angle renamed by whole turns goes through
# `geom_core::period::Period::near`. This gate is a backstop for those
# doors, not the canonical reading: a new `.atan2(` call anywhere else
# with no marker fails, and a marker whose call went away is stale and
# fails, so a marker cannot be left to cover a later call unseen.
#
# EXEMPT, not read: the angle home `crates/geom/src/azimuth.rs`,
# and the scalar implementations of `Real::atan2`
# (`crates/geom-core/src/{real,dual,interval,sym,sym/scalar,sym/read,k_stats}.rs`;
# `sym/scalar.rs` holds `Sym`'s one valuation, which re-valuation calls).
#
# THE CLASSES. Each marker names one; the class says why the site is
# not a door's question. There is NO in-frame class: the angle of a point or
# direction in a carrier's `(u_ref, v_ref)` frame is `Conic::azimuth`'s,
# `Curve3::azimuth`'s or `Azimuth::of(..)`'s question, and a marker
# naming `in-frame` is refused.
#   turn          the angle between two directions, atan2(cross, dot)
#   harmonic      the phase of a harmonic's coefficients, `a cos + b sin`,
#                 read once; a phase read clear of the cut by a choice
#                 between two formulas is `Azimuth::near`'s, and has no class
#   chart         a chart's own closed form (a latitude, a projected
#                 chart, a pcurve's closed form, a torus window's bound)
#   upper-half    a read whose `y` is never negative (a square root, an
#                 absolute value), so it lies clear of `atan2`'s cut and
#                 asks no decision, as `geom::separation` does; at `Real`
#                 there is no door to ask (`geom::surfaces::sheet_apex`)
#   past-at-real  the `(0, τ]` read of a point's turn past a start,
#                 `π + atan2(−y, −x)`, at `T: Real`, where no door
#                 applies (`Azimuth::near` decides, and needs `Decide`);
#                 at `Decide` this read is `Azimuth::near(t + π) − t`
#                 (surgery's `ArcReads::arc_past`)
#   user          an angle the user states or reads (the expression
#                 language's atan2, a mate's angles, a measure, a sketch)
#   awaits-6443   `topo::rim_wedge`'s reads. ONEDOOR's PR 6443, which
#                 they waited on, has merged; they move, and the class
#                 goes, with
#                 `work/kindstructs/frame-azimuth-waits-on-the-frame-module.md`
#
# THE MARKER is read by `site_markers.py`: on the call's line or above
# it in the same statement, the nearest one wins, so one marker covers
# every call of its statement below it. WHAT THIS GATE DOES NOT
# ENFORCE: that the class is true. A new call under a new marker, or a
# call swapped under an old one for a read of another class (an
# in-frame read for a turn), passes; the marker is in the diff, and
# review is where it is held.
#
# ITS SECOND BLIND SPOT is the in-frame read spelled through the door's
# own constructor: `geom::Azimuth::of(w.dot(v_ref), w.dot(u_ref))` by
# hand is the read this gate exists to send to `Conic::azimuth` /
# `Curve3::azimuth` (and `Frame::azimuth`, filed), and no `.atan2(`
# shows it. The sites are listed in
# `work/kindstructs/frame-azimuth-waits-on-the-frame-module.md`.
#
# WHAT IS READ: `.atan2(`, `Real::atan2(` and `libm::atan2(` (the
# spellings of `atan2` on a concrete `f64`, clippy.toml's system-libm
# entries; `libm`'s only in a certification file), whitespace
# allowed before the paren, in every
# `crates/*/src/**/*.rs`, comments and literals out, `#[cfg(test)]`
# modules out. A file is test-only, and not read, where a
# `#[cfg(test)] mod NAME;` declares it (with every file under its
# directory `NAME/`), or where its name ends `_rows.rs`
# or `_fuzz.rs` or starts `test_support`. BLIND SPOTS: a call through
# another path (`geom_core::Real::atan2` is read, `T::atan2(y, x)` and
# `<f64 as Real>::atan2` are not), through a function
# pointer, or inside a macro's expansion; a test-only module declared
# with a `#[path]` attribute or a `cfg` other than `test`. The second
# pass shaped at the first: `grep -rn 'atan2(' crates/*/src | grep -v
# '\.atan2'` lists the path calls by hand.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CLASSES_RE='^(turn|harmonic|chart|upper-half|past-at-real|user|awaits-6443)$'

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.atan2-sites lines=$GATE_VIEW_FILE.atan2-lines files=$GATE_VIEW_FILE.atan2-files
  local total
  if ! total=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
CALL = re.compile(r"(?:\.|\b(?:Real|libm)::)atan2\s*\(")
EXEMPT = {
    "crates/geom/src/azimuth.rs",
    "crates/geom-core/src/dual.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/sym.rs",
    "crates/geom-core/src/real.rs",
    "crates/geom-core/src/sym/scalar.rs",
    "crates/geom-core/src/sym/read.rs",
    "crates/geom-core/src/k_stats.rs",
}
TEST_NAME = re.compile(r"(?:_rows|_fuzz)\.rs$|^test_support")


def strip(text):
    return rust_strip.strip(text, literal_newlines=True)


def matching(text, at):
    depth = 0
    for i in range(at, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i
    return len(text) - 1


CFG_TEST = r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*"


def without_test_mods(text):
    """The text with every `#[cfg(test)] mod NAME { .. }` blanked, its
    newlines kept, so a line keeps its number."""
    out, at = [], 0
    for m in re.finditer(CFG_TEST + r"\{", text):
        if m.start() < at:
            continue
        out.append(text[at:m.start()])
        end = matching(text, m.end() - 1) + 1
        out.append("\n" * text.count("\n", m.start(), end))
        at = end
    out.append(text[at:])
    return "".join(out)


files = sorted(glob.glob("crates/*/src/**/*.rs", recursive=True))
code = {p: strip(open(p, encoding="utf-8").read()) for p in files}
test_only = set()
test_dirs = set()
for path, text in code.items():
    d, stem = os.path.dirname(path), os.path.basename(path)[:-3]
    base = d if stem in ("lib", "mod", "main") else os.path.join(d, stem)
    for m in re.finditer(CFG_TEST + ";", text):
        test_only.add(os.path.join(base, m.group(1) + ".rs"))
        test_dirs.add(os.path.join(base, m.group(1)) + os.sep)

total = 0
read = []
with open(sites_path, "w", encoding="utf-8") as sites, open(lines_path, "w", encoding="utf-8") as view:
    for path in files:
        if (path in EXEMPT or path in test_only or TEST_NAME.search(os.path.basename(path))
                or any(path.startswith(d) for d in test_dirs)):
            continue
        read.append(path)
        rows = without_test_mods(code[path]).split("\n")
        for n, row in enumerate(rows, 1):
            if row.strip():
                view.write(f"{path}:{n}:{row}\n")
            # A site as `site_markers.py` reads it: the file, its line, the
            # word `atan2`, its ordinal on the line, and the line's text.
            for k, _ in enumerate(CALL.finditer(row), 1):
                text = row.replace("\t", " ")
                sites.write(f"{path}\t{n}\tatan2\t{k}\t{text}\n")
                total += 1
with open(files_path, "w", encoding="utf-8") as fh:
    fh.write("\n".join(read) + "\n")
print(total)
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  local marked status=0
  marked=$(python3 -I "$MARKERS" atan2 "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // atan2: CLASS — WHY)"; next }
    NF >= 4 {
      if ($3 == "-") print "UNMARKED " $2
      else if ($3 == "in-frame") print "CLASS " $2 ": an in-frame angle is Conic::azimuth'"'"'s, Curve3::azimuth'"'"'s or geom::Azimuth'"'"'s to read, never a marked site"
      else if ($3 !~ OK) print "CLASS " $2 ": `" $3 "` is not a class (the header lists them)"
      else if ($4 ~ /^[ \t]*$/) print "CLASS " $2 ": " $3 " with no reason"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a production .atan2( call outside geom::azimuth carries no marker (above) — read the angle through its door (Conic::azimuth / Curve3::azimuth / geom::Azimuth::near or ::principal_in, geom::separation, Period::near for a held angle); only a site no door serves is marked '// atan2: CLASS — WHY', on its line or above it in the same statement"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "an atan2 marker has a class the header does not list, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "an atan2 marker covers no .atan2( call (above; the walk up from every call stops before it, or its call is gone): remove it with the call it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every production .atan2( call outside geom::azimuth is marked with its class ($total in all)"
}

plant_new_site() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    y.atan2(x)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    // atan2: turn — the angle between two directions\n    y.atan2(x)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked_on_its_line() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    y.atan2(x) // atan2: turn — the angle between two directions\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_in_frame() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    // atan2: in-frame — a point in a frame\n    y.atan2(x)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_unknown_class() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    // atan2: fine — no such class\n    y.atan2(x)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    // atan2: turn — a call that went\n    y + x\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# Two calls in two statements under one marker: the second is unmarked.
plant_second_unmarked() {
  printf 'pub fn angle(y: f64, x: f64) -> f64 {\n    // atan2: turn — the first\n    let a = y.atan2(x);\n    a + x.atan2(y)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A comment, a string, a test module, a `_rows.rs` file and the exempt
# home are not production calls.
plant_not_sites() {
  printf '// y.atan2(x)\npub const S: &str = "y.atan2(x)";\n#[cfg(test)]\nmod tests {\n    fn f(y: f64) -> f64 { y.atan2(1.0) }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
  printf 'fn f(y: f64) -> f64 { y.atan2(1.0) }\n' > "$1/crates/clean/src/angle_rows.rs"
  printf '#[cfg(test)]\nmod probes;\n' >> "$1/crates/clean/src/lib.rs"
  mkdir -p "$1/crates/clean/src/probes"
  printf 'fn f(y: f64) -> f64 { y.atan2(1.0) }\n' > "$1/crates/clean/src/probes/deep.rs"
  mkdir -p "$1/crates/geom/src"
  printf 'fn f(y: f64) -> f64 { y.atan2(1.0) }\n' > "$1/crates/geom/src/azimuth.rs"
}

# A site after a test module keeps its line: its marker is found.
plant_marked_after_a_test_module() {
  printf '#[cfg(test)]\nmod tests {\n    fn f(y: f64) -> f64 {\n        y.atan2(1.0)\n    }\n}\n' >> "$1/crates/clean/src/lib.rs"
  plant_marked "$1"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "carries no marker" plant_new_site
  gate_selftest_case "carries no marker" plant_second_unmarked
  gate_selftest_case "in-frame angle" plant_in_frame
  gate_selftest_case "is not a class" plant_unknown_class
  gate_selftest_case "covers no .atan2( call" plant_stale
  gate_selftest_passes "a marked site" plant_marked
  gate_selftest_passes "a site marked on its own line" plant_marked_on_its_line
  gate_selftest_passes "a marked site after a test module" plant_marked_after_a_test_module
  gate_selftest_passes "a comment, a string, a test module and a file under its directory, a rows file and the home" plant_not_sites
  printf '%s selftest OK: passes a clean fixture, a marked site (above it or on its line, and after a test module), and calls in comments, strings, test modules, rows files and the home; fires on an unmarked site, a second call under another statement'"'"'s marker, an in-frame class, an unknown class and a stale marker\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
