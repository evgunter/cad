#!/usr/bin/env bash
# span-end-gap-sites.sh — every parameter gap from a span's END metered
# into metres by hand (`Margin::metered(t − t0, rate)` and its `_sup`
# twin) in production code carries a marker at its site,
# `// span-end-gap: CLASS — WHY`, naming the direction argument that
# makes it sound (the census rule, `scripts/gates/README.md`). ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`work/onecopy/a-parameter-gap-metered-by-hand-at-a-span-end-has-no-gate.md`).
# Where a parameter sits against a span's ends is
# `geom_brep::curve_pair::Span`'s reading (`place`, `place_param`,
# `place_param_read`): an end by the raw chord to its point, the side by
# the parameter at the span's SUP speed. How far it stands from an end, in
# metres, is `Span::end_gap` (and `end_gap_widened`, from an end moved
# out by a step): the gap metered at a bound on the speed over the gap
# itself, the inf (`GapMeter::Clear`, its Positive and Negative sound) or
# the sup (`GapMeter::Within`, its Zero sound).
#
# THE BLIND SPOT, first: this gate still finds a site by the NAME of the
# end. A reader that holds a `Span` has the door and no excuse; a reader
# that holds none (the marked sites: a loose circle's own turn, a surface
# chart's domain, a vertex-to-vertex chord) is found only where its end
# is named from the list below. An end under another name, or a gap
# bound to a `let` first, slips it, and is held in review. One known
# reader slips it that way today and carries no marker: `topo/src/ring_path.rs`
# `span_readings`, class own-meter, which binds `t − lo` and `hi − t`
# first and levers them by the crossing's slope (its doc says why). A gap from an end metered at an
# INF speed under-reads arc length: its Positive ("clear of the end") is
# sound, its Zero is not, since it spans up to `(sup/inf)·z` of arc. That
# Zero read as "at the end" put a crossing 5e-7 m from a thin ellipse's
# end at the end (PR 6687's P0). Text cannot tell a site that reads the
# Zero as an end from one that only accepts the Positive, so each site
# states its direction in its marker, and a new one arrives at review
# with the marker in its diff. The marker is read by `site_markers.py`:
# on the site's line or above it in the same statement, the nearest one
# wins. The gate reds on an unmarked site, an unknown class, a marker
# with no reason and a stale marker.
#
# EXEMPT, not read: the home, `crates/geom-brep/src/curve_pair/span.rs`.
#
# THE CLASSES. Each marker names one; the class is the site's direction
# argument.
#   sup           metered at a SUP speed: a Zero is within the band in
#                 arc, so in chord, and reading it as the end is sound
#   exact-rate    the rate is exact (a line's length), so inf and sup are
#                 one reading
#   inside-only   an INF meter whose Positive alone is accepted: a Zero
#                 or a Negative refuses or escalates, never "at the end"
#   chart-domain  a surface chart's coordinate against its domain, metered
#                 at the chart's SUP arm: no carrier span, so no `Span`
#   own-meter     a lane that levers the gap by a slope of its own (its
#                 doc says why), not by the carrier's speed
#
# WHAT IS READ: `Margin::metered(`, `Margin::metered_sup(` and
# `Margin::metered_inf(` whose first argument, read to its own comma with
# brackets balanced, is a difference at its own depth (`a − b`, outer
# parentheses off) of which EXACTLY ONE side holds exactly one span end's
# name: `t0`, `t1`, `lo`, `hi`, `t_lo`, `t_hi`, `start`, `end`, `span.0`,
# `span.1`, `u0`, `u1`, `v0`, `v1`, `w0`, `w1`, `tau` (a whole turn's
# end; a `self.` before any), at any depth, so `t − (t0 − δ)` reads. A
# side holding two names (`t1 − t0`) is an extent, the turn rule's or
# certification's question, not a place, as is a difference of two. In
# every `crates/*/src/**/*.rs`, comments and literals out,
# `#[cfg(test)]` modules out, test-only files out as `atan2-sites.sh`
# reads them. BLIND SPOTS: a gap spelled `Margin::of((t − t0) * speed)`
# or through a `let` first (`let gap = t − t0; Margin::metered(gap, …)`),
# an end under another name, and a meter applied inside a helper. The
# review of a new end read is where those are held.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CLASSES_RE='^(sup|exact-rate|inside-only|chart-domain|own-meter)$'

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.gap-sites lines=$GATE_VIEW_FILE.gap-lines files=$GATE_VIEW_FILE.gap-files
  local total
  if ! total=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
CALL = re.compile(r"Margin::(metered(?:_sup|_inf)?)\(")
END = re.compile(r"(?<![\w.])(?:self\.)?(?:t0|t1|lo|hi|t_lo|t_hi|start|end|span\.0|span\.1|u0|u1|v0|v1|w0|w1|tau)(?![\w(])")


def first_argument(text, at):
    """The call's first argument from `at` (just past its `(`), to the
    comma at its own depth: brackets balanced, so a nested end reads."""
    depth = 0
    for i in range(at, len(text)):
        c = text[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                return text[at:i]
            depth -= 1
        elif c == "," and depth == 0:
            return text[at:i]
    return text[at:]


def operands(arg):
    """`arg` split at its top-level binary minus, outer parentheses off;
    `None` where it is no difference at its own depth."""
    arg = arg.strip()
    while arg.startswith("(") and first_argument(arg, 1) == arg[1:-1] and arg.endswith(")"):
        arg = arg[1:-1].strip()
    depth, prev = 0, ""
    for i, c in enumerate(arg):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "-" and depth == 0 and prev and prev not in "(,*/+-=<>" and arg[i + 1:i + 2] != ">":
            return arg[:i], arg[i + 1:]
        if not c.isspace():
            prev = c
    return None
EXEMPT = {"crates/geom-brep/src/curve_pair/span.rs"}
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
        text = without_test_mods(code[path])
        rows = text.split("\n")
        for n, row in enumerate(rows, 1):
            if row.strip():
                view.write(f"{path}:{n}:{row}\n")
        for m in CALL.finditer(text):
            pair = operands(first_argument(text, m.end()))
            # An operand names an end where it holds exactly one end's name;
            # two (`t1 − t0`) make it an extent, which names no place.
            names = [len(END.findall(side)) == 1 for side in pair] if pair else None
            if names is None or names[0] == names[1]:
                continue
            # A site as `site_markers.py` reads it: the file, its line, the
            # meter's name, its ordinal among that name's calls on the
            # line, and the line's text.
            word = m.group(1)
            n = text.count("\n", 0, m.start()) + 1
            row_start = text.rfind("\n", 0, m.start()) + 1
            ordinal = len(re.findall(r"(?<![A-Za-z0-9_])" + word + r"(?![A-Za-z0-9_])", text[row_start:m.end()]))
            sites.write(f"{path}\t{n}\t{word}\t{ordinal}\t{rows[n - 1].replace(chr(9), ' ')}\n")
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
  marked=$(python3 -I "$MARKERS" span-end-gap "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // span-end-gap: CLASS — WHY)"; next }
    # path, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($3 == "-") print "UNMARKED " $2
      else if ($3 !~ OK) print "CLASS " $2 ": `" $3 "` is not a class (the header lists them)"
      else if ($4 ~ /^[ \t]*$/) print "CLASS " $2 ": " $3 " with no reason"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a parameter gap from a span's end metered by hand arrived with no marker (above) — read the parameter's place through geom_brep::curve_pair::Span (place, place_param, place_param_read), or, where only a Positive is accepted, mark it '// span-end-gap: CLASS — WHY' with its direction class and argue it in review"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a span-end-gap marker has a class the header does not list, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a span-end-gap marker covers no hand-metered end gap (above; the walk up from every site stops before it, or its site is gone): remove it with the gap it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every hand-metered parameter gap from a span's end is marked with its direction class ($total in all)"
}

plant_new_site() {
  printf 'pub fn gap(t: f64, t0: f64) -> f64 { Margin::metered(t - t0, s) }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn gap(t: f64, t0: f64) -> f64 {\n    // span-end-gap: inside-only — a gap that went\n    t - t0\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_bad_class() {
  printf 'pub fn gap(t: f64, t0: f64) -> f64 {\n    // span-end-gap: at-end — no such class\n    Margin::metered(t - t0, s)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() {
  printf 'pub fn gap(t: f64, t0: f64) -> f64 {\n    // span-end-gap: inside-only — only a Positive is accepted\n    Margin::metered(t - t0, s)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# The call split over lines inside a `decide(..)`: the marker above the
# argument still covers it, and a second call under the next statement
# does not.
plant_marked_split() {
  printf 'pub fn gap(t: f64, t0: f64) -> Sign {\n    decide(\n        "gap",\n        // span-end-gap: sup — at the sup speed\n        Margin::metered_sup(\n            t - t0,\n            s,\n        ),\n        band,\n    )\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_second_unmarked() {
  printf 'pub fn gap(t: f64, t0: f64) -> f64 {\n    // span-end-gap: sup — the first\n    let a = Margin::metered_sup(t - t0, s);\n    Margin::metered(t - t1, s)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# An extent (both operands ends), a gap between two free parameters, a
# comment, a test module and the home are not sites.
plant_not_sites() {
  printf 'pub fn len(t0: f64, t1: f64) -> f64 { Margin::metered(t1 - t0, s) }\npub fn ord(a: f64, b: f64) -> f64 { Margin::metered(b - a, s) }\n// Margin::metered(t - t0, s)\n#[cfg(test)]\nmod tests {\n    fn f(t: f64, t0: f64) -> f64 { Margin::metered(t - t0, s) }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
  mkdir -p "$1/crates/geom-brep/src/curve_pair"
  printf 'fn f(t: f64, t0: f64) -> f64 { Margin::metered(t - t0, s) }\n' > "$1/crates/geom-brep/src/curve_pair/span.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "arrived with no marker" plant_new_site
  gate_selftest_case "arrived with no marker" plant_second_unmarked
  gate_selftest_case "covers no hand-metered end gap" plant_stale
  gate_selftest_case "is not a class" plant_bad_class
  gate_selftest_passes "a marked site" plant_marked
  gate_selftest_passes "a marked site split over lines" plant_marked_split
  gate_selftest_passes "an extent, a free gap, a comment, a test module and the home" plant_not_sites
  printf '%s selftest OK: passes a clean fixture, a marked site (on one line or split), and extents, free gaps, comments, test modules and the home; fires on an unmarked site, a second site under another statement'"'"'s marker, a stale marker and an unknown class\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
