#!/usr/bin/env bash
# period-spelling.sh — every spelling of a whole turn in production code
# outside its homes carries a marker at its site, `// period: CLASS —
# WHY`, naming its class. The census rule (`scripts/gates/README.md`): a
# site that does not read its turn from where it is stated says why where
# it stands, not in a stored table.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`work/onecopy/a-turn-is-still-spelled-outside-its-carriers-period.md`).
# A turn is read from where it is stated:
# - a carrier's period (`geom::Curve3::period`, `Circle::period`,
#   `Ellipse::period`), or a chart's (`geom::Surface::angle_periods`);
# - a conic kind's own statement where only a `Conic` is held
#   (`geom::conic_period`);
# - `geom_core::period::Period::angle()` for an angle by construction.
# The spellings this gate counts are `from_f64(TAU)` (any `consts::`
# path), `2.0 * PI` and a bare `TAU`. `T::tau()` is the scalar's own τ,
# which `Period::angle` reads, and is not counted. A new spelling with no
# marker fails, and a marker whose spelling went away is stale and fails.
# The marker is read by `site_markers.py`: on the site's line or above it
# in the same statement, the nearest one wins. That the class is true is
# held in review, where the marker is in the diff. A hand census missed the sites PR 6788's review found; this
# gate finds the next one only in the three shapes it counts. It does not
# see `T::tau()`, `2.0 * T::pi()`, `two * T::pi()`, `T::pi() + T::pi()`,
# `PI * 2.0` or `Interval::tau()`, nor the uses of a `const ... = TAU`
# alias; those sites are filed in
# `work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md`.
#
# EXEMPT, not read: the period home `crates/geom-core/src/period.rs`,
# and the scalar implementations of τ (`crates/geom-core/src/{real,dual,
# interval,sym}.rs`).
#
# THE CLASSES. Each marker names one:
#   angle     an angle by construction (a rotation, a sweep's or a view's
#             angle, phases round a full turn) at `f64`, where
#             `Period::angle()` would read the same τ
#   constant  a 2π that is no period (a normal density's `√(2π)`)
#   home      an enclosure or bracket of τ itself, the number, not a turn
#   fixture   a test oracle or fixture compiled for test support
#   owed      a site that should read its carrier's or chart's period,
#             filed (`work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md`)

set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CLASSES_RE='^(angle|constant|home|fixture|owed)$'

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.period-sites lines=$GATE_VIEW_FILE.period-lines files=$GATE_VIEW_FILE.period-files
  local total
  if ! total=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
CALL = re.compile(r"from_f64\(\s*(?:(?:core|std)::f64::consts::|f64::consts::)?TAU\s*\)|\b2\.0\s*\*\s*(?:(?:core|std)::f64::consts::)?PI\b|(?<![\w:])TAU\b|(?<=consts::)TAU\b")
EXEMPT = {
    "crates/geom-core/src/period.rs",
    "crates/geom-core/src/real.rs",
    "crates/geom-core/src/dual.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/sym.rs",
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

WORD = re.compile(r"(?<![A-Za-z0-9_])(TAU|PI)(?![A-Za-z0-9_])")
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
            start = text.rfind("\n", 0, m.start()) + 1
            if text[start:m.start()].lstrip().startswith(("use ", "pub use ")):
                continue
            # A site as `site_markers.py` reads it: the file, the line its
            # word (`TAU` or `PI`) stands on, the word, its ordinal among
            # that word's matches on the line, and the line's text.
            word = WORD.findall(m.group(0))[-1]
            n = text.count("\n", 0, m.end()) + 1
            row_start = text.rfind("\n", 0, m.end()) + 1
            ordinal = sum(1 for w in WORD.finditer(text, row_start, m.end()) if w.group(1) == word)
            line = rows[n - 1].replace("\t", " ")
            sites.write(f"{path}\t{n}\t{word}\t{ordinal}\t{line}\n")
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
  marked=$(python3 -I "$MARKERS" period "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // period: CLASS — WHY)"; next }
    NF >= 4 {
      if ($3 == "-") print "UNMARKED " $2
      else if ($3 !~ OK) print "CLASS " $2 ": `" $3 "` is not a class (the header lists them)"
      else if ($4 ~ /^[ \t]*$/) print "CLASS " $2 ": " $3 " with no reason"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a whole turn is spelled in production code outside its homes with no marker (above) — read it from where it is stated (the carrier's period: Curve3::period, Circle::period, Ellipse::period; a chart's: Surface::angle_periods; a conic's: geom::conic_period; an angle by construction: geom_core::period::Period::angle()); only a site none of those serves is marked '// period: CLASS — WHY', on its line or above it in the same statement"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a period marker has a class the header does not list, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a period marker covers no spelling of a turn (above; the walk up from every site stops before it, or its site is gone): remove it with the spelling it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every production spelling of a turn outside its homes is marked with its class ($total in all)"
}

plant_new_site() {
  printf 'pub fn turn() -> f64 {\n    2.0 * core::f64::consts::PI\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_from_f64() {
  printf 'pub fn turn<T: Real>() -> T {\n    T::from_f64(core::f64::consts::TAU)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_bare() {
  printf 'use core::f64::consts::TAU;\npub fn turn() -> f64 {\n    TAU\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() {
  printf 'pub fn turn() -> f64 {\n    // period: angle — a full turn by construction\n    2.0 * core::f64::consts::PI\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# The spelling split over two lines: the marker above its statement
# still covers it.
plant_marked_split() {
  printf 'pub fn turn() -> f64 {\n    // period: angle — a full turn by construction\n    2.0 *\n        core::f64::consts::PI\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_bad_class() {
  printf 'pub fn turn() -> f64 {\n    // period: period — no such class\n    2.0 * core::f64::consts::PI\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn turn() -> f64 {\n    // period: angle — a spelling that went\n    1.0\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# Two spellings in two statements under one marker: the second is unmarked.
plant_second_unmarked() {
  printf 'pub fn turn() -> f64 {\n    // period: angle — the first\n    let a = 2.0 * core::f64::consts::PI;\n    a + core::f64::consts::TAU\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A comment, a string, a `use`, a test module, a `_rows.rs` file, a file
# under a test-mounted directory and the period home are not sites.
plant_not_sites() {
  printf '// 2.0 * PI\npub const S: &str = "TAU";\nuse core::f64::consts::TAU;\n#[cfg(test)]\nmod tests {\n    fn f() -> f64 { 2.0 * core::f64::consts::PI }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
  printf 'fn f() -> f64 { core::f64::consts::TAU }\n' > "$1/crates/clean/src/turn_rows.rs"
  printf '#[cfg(test)]\nmod probes;\n' >> "$1/crates/clean/src/lib.rs"
  mkdir -p "$1/crates/clean/src/probes"
  printf 'fn f() -> f64 { core::f64::consts::TAU }\n' > "$1/crates/clean/src/probes/deep.rs"
  mkdir -p "$1/crates/geom-core/src"
  printf 'fn f() -> f64 { core::f64::consts::TAU }\n' > "$1/crates/geom-core/src/period.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "with no marker" plant_new_site
  gate_selftest_case "with no marker" plant_from_f64
  gate_selftest_case "with no marker" plant_bare
  gate_selftest_case "with no marker" plant_second_unmarked
  gate_selftest_case "is not a class" plant_bad_class
  gate_selftest_case "covers no spelling" plant_stale
  gate_selftest_passes "a marked site" plant_marked
  gate_selftest_passes "a marked site split over two lines" plant_marked_split
  gate_selftest_passes "a comment, a string, a use, a test module and a file under its directory, a rows file and the home" plant_not_sites
  printf '%s selftest OK: passes a clean fixture, a marked site (on one line or split), and spellings in comments, strings, uses, test modules, rows files and the home; fires on an unmarked 2.0 * PI, from_f64(TAU) and bare TAU, a second spelling under another statement'"'"'s marker, a marker of no class and a stale marker\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
