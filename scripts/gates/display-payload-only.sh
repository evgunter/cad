#!/usr/bin/env bash
# display-payload-only.sh — a refusal's `Display` carries only its
# payload; its ending exists only through `render(at)`, at the door that
# reads it. ONE home; ci.yml's `lint` job runs every gate in this
# directory.
#
# THE RULE (`geom_brep::recourse::Ended`; PCERT E1e, from Ev's ruling on
# PR 5838). An ending is read at a door (`recourse::Reading`: a build or
# at rest, or `ReadAt::File`, the import door). A `Display` cannot know
# which door reads it, so a `Display` that spelled one answered every
# other door's question with that one's answer.
#
# WHAT THIS GATE HOLDS, over production code (every `crates/*/src` file
# but the test-only mounts, and in it no inline `#[cfg(test)]` module;
# comments and string literals stripped):
#
#  1. NO BODY THAT WRITES A PAYLOAD REACHES AN ENDING. Two kinds of
#     body are read:
#     - every `impl … Display for …` body. It may not spell a reading
#       (`Reading::`, `ReadAt::`), call `render…(` (a `render(f, …)`
#       formatter helper excepted), `.ended(`, `Ended::ended(`,
#       `defect_ending(`, `defect_after(`, `builders_ending(`,
#       `unreadable_margin_note(`, `recourse::at_build(` /
#       `at_rest(`, `read_at(_, Some(…))`, its own `write(f, Some(…))`, or `.ending(…)` with anything but a
#       constant lever (an all-caps constant, or a `.recourse` field);
#     - every function that takes an optional reading,
#       `…: Option<ReadAt>`: the `write(f, at)` that
#       `geom_brep::ended_by_write!` wraps, `EulerOpError::text`, a
#       decision's `written(diag, at)`. Its `None` is the payload, so it
#       may reach an ending only through the `at` a `Some` binds. It may
#       not spell a reading (`ReadAt::is_build`, the one door test,
#       excepted), call `Ended::ended(`, `read_at(_, Some(…))` or
#       `write(f, Some(…))`. `geom_brep::recourse`, the mechanism's
#       home, is not read.
#  2. EVERY PRODUCTION SPELLING SITE CARRIES ITS READING AT THE SITE,
#     `// reads-at: READING — WHY` (the census rule,
#     `scripts/gates/README.md`): `Reading::Build` and
#     `recourse::at_build(` are `build`, `Reading::AtRest` and
#     `recourse::at_rest(` are `at_rest`, `ReadAt::File` is `import`. Only the path-qualified
#     `recourse::at_…(` is a reading: a bare `at_rest(` is another
#     function. The marker's READING must be the
#     one spelled, and WHY says which door this is. A new site reds
#     until its marker is written, so it is added knowingly with its
#     reason beside it, and a marker whose site went is stale and reds.
#     The marker is read by `site_markers.py`: on the site's line or
#     above it in the same statement, the nearest one wins. The
#     mechanism's home, `geom_brep::recourse`, where the readings are
#     declared, is not read.
#
# WHAT STAYS BLIND.
#  - A reading reached through a variable (`render(at)`, a door's `at`
#    passed down) is not a spelling: that is the point, the reading
#    travels from the door. Inside an optional body the gate does not
#    tell a `Some` arm from a `None` arm. An unwrapped `at` exists only
#    in a `Some` arm, so a call taking it cannot sit in a `None` arm.
#    But a `.ending(…)` or `defect_ending(…)` taking a reading built some
#    other way there is not seen. Review holds that, and the rows that
#    pin a type's payload against its door renders (`TrimOffFace`'s,
#    the split's) hold it where they exist.
#  - A helper that spells a reading inside it, called from a body, passes
#    rule 1. The helper is counted under rule 2 in its own file, so the
#    site is marked but its caller is not named.
#  - A constant ending string (`KERNEL_DEFECT_ENDING`, validate's
#    `DEFECT`) is text, not a reading, and a body that writes one is not
#    caught. Such a constant answers one door at every door; the
#    remaining ones, and the fixed-door helpers, are listed by
#    `file:line` in
#    `work/pcert/a-displays-constant-ending-answers-one-door-at-every-door.md`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

gate() {
  gate_require_crate_sources
  gate_production_sources
  local report
  local sites=$GATE_VIEW_FILE.reading-sites lines=$GATE_VIEW_FILE.reading-lines files=$GATE_VIEW_FILE.reading-files
  if ! report=$(python3 - "$sites" "$lines" "$files" "${GATE_PRODUCTION_FILES[@]}" <<'PY'
import os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402
from rust_strip import matching  # noqa: E402
from site_scan import without_test_mods  # noqa: E402

sites_path, lines_path, files_path, files = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]


def strip(text):
    return rust_strip.strip(text, literal_newlines=True)


DISPLAY = re.compile(r"\bimpl\b[^{;]*?\bDisplay\s+for\s+[^{;]*\{")
# A function that takes an optional reading (`at: Option<ReadAt>`): a
# refusal's `write(f, at)` (what `ended_by_write!` wraps), `text(at)`,
# a decision's `written(diag, at)`. Its body writes the payload when
# `at` is `None` and may end it only through that `at`.
OPTIONAL = re.compile(
    r"\bfn\s+\w+\s*(?:<[^>]*>)?\s*\([^)]*?:\s*Option\s*<\s*(?:[\w:]*::)?ReadAt\s*>[^)]*\)[^{;]*\{"
)
# What reaches an ending, in any of the bodies.
BOTH = [
    r"\bReading::",
    r"\bReadAt::(?!is_build\b)",
    r"\bEnded::ended\s*\(",
    r"\bread_at\s*\([^;]*?,\s*Some\s*\(",
    r"\bwrite\s*\(\s*f\s*,\s*Some\s*\(",
]
# What reaches an ending only in a `Display`: a `write(f, at)` reaches
# these through the `at` a `Some` arm binds, which a `None` arm does
# not have.
DISPLAY_ONLY = [
    r"\brender\w*\s*\((?!\s*f\s*[,)])",
    r"\.ended\s*\(",
    r"\b(?:defect_ending|defect_after|builders_ending)\s*\(",
    r"\bunreadable_margin_note\s*\(",
    r"\brecourse::at_(?:build|rest)\s*\(",
    # An ending taken with anything but a constant lever.
    r"\.ending\s*\((?!\s*(?:[\w:]*::)?[A-Z][A-Z0-9_]*\s*\)|\s*[\w.]*\.recourse\s*\))",
]
SPELLS = re.compile("|".join(BOTH + DISPLAY_ONLY))
SPELLS_OPTIONAL = re.compile("|".join(BOTH))
# Only the mechanism's own home spells a reading inside an optional
# body (`at_build`, `at_rest`, `read_at`).
HOME = "crates/geom-brep/src/recourse.rs"
# Each reading's spellings: the path one goes through, and what follows it.
KEYS = [
    ("build", (("Reading::", r"Build\b"), ("recourse::", r"at_build\s*\("))),
    ("at_rest", (("Reading::", r"AtRest\b"), ("recourse::", r"at_rest\s*\("))),
    ("import", (("ReadAt::", r"File\b"),)),
]
KEYS = [(key, tuple(path for path, _ in spelled), re.compile("|".join(r"\b" + path + rest for path, rest in spelled)))
        for key, spelled in KEYS]

WORD = re.compile(r"(?<![A-Za-z0-9_])(Build|AtRest|File|at_build|at_rest)(?![A-Za-z0-9_])")
offences, counts = [], {}
sites = open(sites_path, "w", encoding="utf-8")
view = open(lines_path, "w", encoding="utf-8")
read = []
for path in files:
    with open(path, encoding="utf-8") as fh:
        code = without_test_mods(strip(fh.read()))
    rows = code.split("\n")
    for pat, word, spells in ((DISPLAY, "Display", SPELLS), (OPTIONAL, "ReadAt", SPELLS_OPTIONAL)):
        if word not in code or (pat is OPTIONAL and path == HOME):
            continue
        for m in pat.finditer(code):
            body = code[m.end() - 1:matching(code, m.end() - 1) + 1]
            for s in spells.finditer(body):
                line = code.count("\n", 0, m.end() - 1 + s.start()) + 1
                offences.append(f"{path}:{line}: {s.group(0)}")
    if path == HOME:
        continue
    read.append(path)
    before = sum(counts.values())
    for key, paths, pat in KEYS:
        for m in pat.finditer(code) if any(p in code for p in paths) else ():
            # A site as `site_markers.py` reads it: the file, its line,
            # the reading's last word, its ordinal among that word's
            # matches on the line, the reading as payload, and the line.
            n = code.count("\n", 0, m.start()) + 1
            word = WORD.findall(m.group(0))[-1]
            row_start = code.rfind("\n", 0, m.start()) + 1
            ordinal = sum(1 for w in WORD.finditer(code, row_start, m.end()) if w.group(1) == word)
            sites.write(f"{path}\t{n}\t{word}\t{ordinal}\t{key}\t{rows[n - 1].replace(chr(9), ' ')}\n")
            counts[key] = counts.get(key, 0) + 1
    if sum(counts.values()) > before:
        view.write(rust_strip.records(path, rows))
sites.close()
view.close()
with open(files_path, "w", encoding="utf-8") as fh:
    fh.write("\n".join(read) + "\n")

for o in offences:
    print("DISPLAY " + o)
for key, *_ in KEYS:
    print(f"TOTAL {key} {counts.get(key, 0)}")
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if grep -q '^DISPLAY ' <<<"$report"; then
    grep '^DISPLAY ' <<<"$report"
    gate_error "a Display impl, or a write(f, at) body, reaches an ending: a refusal's Display is its payload alone. Write the type once as \`fn write(&self, f, at: Option<ReadAt>)\` (\`geom_brep::ended_by_write!\`), nest refusals through \`recourse::read_at(e, at)\`, and let the door that reports it call \`render(at)\` with its own reading"
    exit 1
  fi
  local marked status=0
  marked=$(python3 -I "$MARKERS" reads-at "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts failed=0
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // reads-at: READING — WHY)"; next }
    # path, the reading spelled, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($4 == "-") print "UNMARKED " $3 " (" $2 ")"
      else if ($4 != $2) print "CLASS " $3 ": the marker says `" $4 "` where the site spells " $2
      else if ($5 ~ /^[ \t]*$/) print "CLASS " $3 ": " $4 " with no reason"
    }' | sort -u)
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a production site spells a reading with no marker (above) — a door renders at its own reading, and a nested refusal ended at another door than its reader's is a finding to file; a site that is its door's reading says so, '// reads-at: build|at_rest|import — WHY', on its line or above it in the same statement"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a reading marker names another reading than its site spells, has no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a reading marker covers no spelling of a reading (above; the walk up from every site stops before it, or its site is gone): remove it with the site it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "no Display or write(f, at) body reaches an ending; every production spelling site marked with its reading (build $(sed -n 's/^TOTAL build //p' <<<"$report"), at rest $(sed -n 's/^TOTAL at_rest //p' <<<"$report"), import $(sed -n 's/^TOTAL import //p' <<<"$report"))"
}

plant_display_renders() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        f.write_str(&self.render(Reading::Build))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_display_spells_through_a_variable() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        write!(f, "{}", self.inner.render(at))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_new_site() {
  printf 'pub fn door(e: &E) -> String { e.render(Reading::AtRest) }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked_sites() {
  printf 'pub fn door(e: &E, file: C) -> (String, String) {\n    (\n        // reads-at: build — the build that ran it\n        e.render(Reading::Build),\n        // reads-at: import — the file it came from\n        e.render(ReadAt::File(file)),\n    )\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_wrong_reading() {
  printf 'pub fn door(e: &E) -> String {\n    // reads-at: build — not what it spells\n    e.render(Reading::AtRest)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn door(e: &E) -> String {\n    // reads-at: at_rest — a site that went\n    e.payload()\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_unmarked_door() {
  printf 'pub fn door(e: &E, at: Option<ReadAt>) -> String {\n    e.render(geom_brep::recourse::at_rest(at))\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# Each spelling of a reading, alone in its file.
READINGS=('Reading::Build:build' 'recourse::at_build(at):build' 'Reading::AtRest:at_rest'
  'recourse::at_rest(at):at_rest' 'ReadAt::File(file):import')
plant_spelling_alone() {
  mkdir -p "$2/crates/planted/src"
  printf 'pub fn door(e: &E) -> String { e.render(%s) }\n' "$1" > "$2/crates/planted/src/lib.rs"
}

# The mechanism's home declares the readings and is not read.
plant_home() {
  mkdir -p "$1/crates/geom-brep/src"
  printf 'pub fn at_build(at: Option<ReadAt>) -> Option<ReadAt> { at.map(|_| ReadAt::Run(Reading::Build)) }\n' > "$1/crates/geom-brep/src/recourse.rs"
}

# A formatter helper named `render`, a payload Display, a test module's
# spelling and a comment's are none of them a door's spelling.
plant_not_sites() {
  printf 'impl core::fmt::Display for M {\n    fn fmt(&self, f: &mut F) -> R {\n        self.render(f, |x, f| x.fmt(f))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
  printf '// e.render(Reading::Build)\n#[cfg(test)]\nmod tests {\n    fn t(e: &E) -> String { e.render(Reading::Build) }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

# The shapes review 6430 r1 showed passing the first version of rule 1,
# one case each: a Display through `Ended::ended`, `read_at(_, Some)`,
# `defect_ending`, its own `write(f, Some)` and `.ending(reading)`, and a
# `write(f, at)` body that renders at a build whatever `at` is.
plant_display_ufcs() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        f.write_str(&geom_brep::recourse::Ended::ended(&self.0, self.1))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_display_read_at_some() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        write!(f, "{}", read_at(&self.0, Some(self.1)))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_display_defect_ending() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        f.write_str(geom_brep::recourse::defect_ending(self.1))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_display_defect_after() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        write!(f, "x{}", geom_brep::recourse::defect_after(self.1))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_display_builders_ending() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        write!(f, "x{}", geom_brep::recourse::builders_ending("r", self.1))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_display_write_some() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        self.write(f, Some(self.1))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_display_ending_of_a_reading() {
  printf 'impl core::fmt::Display for E {\n    fn fmt(&self, f: &mut F) -> R {\n        f.write_str(&self.0.ending(self.1))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
plant_write_body_renders_at_a_build() {
  printf 'impl E {\n    fn write(&self, f: &mut F, at: Option<geom_brep::recourse::ReadAt>) -> R {\n        f.write_str(&self.0.render(Reading::Build))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}
# A write(f, at) body that ends only through its `at`, and a Display of
# a constant lever, are no door's spelling.
plant_write_body_through_at() {
  printf 'impl E {\n    fn write(&self, f: &mut F, at: Option<geom_brep::recourse::ReadAt>) -> R {\n        match at {\n            Some(at) if at.is_build() => f.write_str(&self.0.render(at)),\n            // reads-at: build — the nested refusal is the build'"'"'s\n            _ => write!(f, "{} {}", read_at(&self.1, at), read_at(&self.2, geom_brep::recourse::at_build(at))),\n        }\n    }\n}\nimpl core::fmt::Display for L {\n    fn fmt(&self, f: &mut F) -> R {\n        f.write_str(&self.0.ending(COINCIDENCE_RECOURSE))\n    }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "reaches an ending" plant_display_renders
  gate_selftest_case "reaches an ending" plant_display_spells_through_a_variable
  gate_selftest_case "reaches an ending" plant_display_ufcs
  gate_selftest_case "reaches an ending" plant_display_read_at_some
  gate_selftest_case "reaches an ending" plant_display_defect_ending
  gate_selftest_case "reaches an ending" plant_display_defect_after
  gate_selftest_case "reaches an ending" plant_display_builders_ending
  gate_selftest_case "reaches an ending" plant_display_write_some
  gate_selftest_case "reaches an ending" plant_display_ending_of_a_reading
  gate_selftest_case "reaches an ending" plant_write_body_renders_at_a_build
  gate_selftest_passes "a write body that ends only through its at, and a constant lever" plant_write_body_through_at
  gate_selftest_case "with no marker" plant_new_site
  gate_selftest_case "with no marker" plant_unmarked_door
  local spelled
  for spelled in "${READINGS[@]}"; do
    gate_selftest_case --also "UNMARKED crates/planted/src/lib.rs:1 (${spelled##*:})" "with no marker" plant_spelling_alone "${spelled%:*}"
  done
  gate_selftest_case "where the site spells at_rest" plant_wrong_reading
  gate_selftest_case "covers no spelling" plant_stale
  gate_selftest_passes "two marked sites" plant_marked_sites
  gate_selftest_passes "the mechanism's home" plant_home
  gate_selftest_passes "a formatter helper, a test module and a comment" plant_not_sites
  printf '%s selftest OK: passes a clean fixture, marked sites, the mechanism'"'"'s home, a formatter helper, a test module, a comment, a write body ending only through its at and a constant lever; fires on a Display that renders at a reading or through a variable, through Ended::ended, read_at(_, Some), defect_ending, defect_after, builders_ending, write(f, Some) or .ending(reading), on a write body that renders at a build, and on an unmarked spelling site (each spelling alone in its file), a marker naming another reading and a stale marker\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
