#!/usr/bin/env bash
# any-climb-pins.sh — every production `climb`/`climb_evidence` under
# `Answering::Any` names, at its site, its pin (a test), the work row
# with the fixture its pin needs, or the proof that none is needed. ONE
# home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (work/onecopy/door-searches-left-on-the-hand-rolled-ladder.md,
# closed into work/standing/t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer.md).
# An `Any` ladder answers past a reading it kept in band, and records that
# run superseded. That path is the port's whole reason, and a first-refusal
# loop put back in its place passes every test that never keeps a reading
# ahead of an answer. So each site names its pin: a test that reads the
# production function with a kept reading ahead of an answering rung (or
# ranks two kept readings), red under a first-refusal loop. A site with no
# cheap fixture names the row that carries it, and that row must exist.
#
# WHAT IS READ: production sources (`crates/*/src`, less test-only mounts
# and `#[cfg(test)]` items) for every ladder that answers past a kept rung:
# `Answering::Any` (the argument of an entry point that takes an
# `Answering`), and each call of an entry point that takes none
# (`climb_agreeing`, `climb_differing`), the entry points read off
# `crates/geom-core/src/ladder.rs` (`gate_ladder_entry_points`).
#
# THE MARKER (`scripts/gates/README.md`, "What a census compares the tree
# against"): each site carries, on its line or on the comment lines above
# it in the same statement (`site_markers.py`'s walk), one of
#
#     // any-climb: pin — <test fn>      a `#[test]`/`#[rstest]` fn under
#                                        `crates/`, red under a
#                                        first-refusal loop;
#     // any-climb: row — <id>           no cheap fixture: `work/**/<id>.md`
#                                        names the one its pin needs;
#     // any-climb: proof — <slug>: why  no input reaches past a kept rung,
#                                        and why.
#
# The first word after the dash is the reference; what follows it is
# free. The gate (`any_climb_pins.py` reads the walk's report) reds on an
# unmarked ladder, an unknown class, a pin that names no test, a row that
# names no file, a proof with no reason, and a marker no ladder's walk
# reaches. There is no table and no count. `scripts/any-first-mutant.sh`
# reads the same markers for its plan.
#
# WHAT IT CANNOT SEE: a ladder whose `Answering` value is a variable, or
# `Any` through `read_identity` (its own rows pin it); and whether a pin
# reaches its site, which `scripts/any-first-mutant.sh` runs nightly.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

HOME_FILE=crates/geom-core/src/ladder.rs
MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CHECK="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/any_climb_pins.py"

gate() {
  gate_require_crate_sources
  gate_production_sources
  local -a files=()
  local f
  for f in "${GATE_PRODUCTION_FILES[@]}"; do
    [ "$f" = "$HOME_FILE" ] || files+=("$f")
  done
  # The ladder's entry points (`gate_ladder_entry_points`, the one list):
  # one that takes an `Answering` supersedes kept rungs only under `Any`,
  # so its sites are the `Answering::Any` it is called with; one that
  # takes none (`climb_agreeing`, `climb_differing`) may supersede one on
  # any answer, so each call of it is a site.
  gate_ladder_entry_points
  local unanswered
  unanswered=$(GATE_ENTRIES="$GATE_LADDER_ENTRY_POINTS" python3 - "$HOME_FILE" <<'PY'
import os, re, sys
src = open(sys.argv[1]).read()
out = []
for name in os.environ["GATE_ENTRIES"].split():
    m = re.search(r"^pub fn " + re.escape(name) + r"\b(.*?)\{", src, re.M | re.S)
    if m and not re.search(r"\bAnswering\b", m.group(1)):
        out.append(name)
print("|".join(out))
PY
)
  local site='Answering::Any\b'
  [ -n "$unanswered" ] && site="$site|(^|[^A-Za-z_0-9:]|::)($unanswered)(::<[^;{]*>)?[[:space:]]*\("
  local lines=$GATE_VIEW_FILE.any-lines sites=$GATE_VIEW_FILE.any-sites list=$GATE_VIEW_FILE.any-files
  printf '%s\n' "${files[@]}" > "$list"
  gate_rust_code --skip-cfg-test "${files[@]}" > "$lines"
  # Each ladder as a `site_markers.py` SITES record: the file, the line,
  # the word the site matched (`Any`, or the entry point's name), its
  # ordinal 1, and the line's text.
  gate_grep -E "$site" < "$lines" | GATE_UNANSWERED="$unanswered" gate_record_awk '
    gate_record_split($0) {
      t = GR_TEXT; gsub(/\t/, " ", t); w = "Any"
      if (t !~ /Answering::Any/ && ENVIRON["GATE_UNANSWERED"] != "" && match(t, ENVIRON["GATE_UNANSWERED"])) w = substr(t, RSTART, RLENGTH)
      print GR_FILE "\t" GR_LINE "\t" w "\t1\t" t
    }' > "$sites"
  local marked status=0
  marked=$(python3 -I "$MARKERS" any-climb "$sites" "$lines" "$list") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local report
  report=$(printf '%s\n' "$marked" | python3 -I "$CHECK")
  if [ -n "$report" ]; then
    printf '%s\n' "$report"
    gate_error "an Any ladder is unmarked or its marker names nothing (above): mark it '// any-climb: pin — <test fn>' (a test with a kept reading ahead of an answer, red under a first-refusal loop), '// any-climb: row — <id>' (the work row that carries its fixture) or '// any-climb: proof — <slug>: why', on its line or above it in the same statement"
    exit 1
  fi
  gate_ok "every production ladder that answers past a kept rung names its pin, its row or its proof ($(wc -l < "$sites") sites)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom-core/src"
  printf 'pub fn climb<I>(answering: Answering, rungs: I) {}\npub fn climb_differing<I>(rungs: I) {}\n' > "$1/$HOME_FILE"
  mkdir -p "$1/work/p"
  printf -- '---\nid: carrier\n---\n' > "$1/work/p/carrier.md"
}

# A search whose one ladder sits under MARKER (a comment line, or nothing).
plant_search_under() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn search() {\n    %s\n    climb(Answering::Any, xs, f);\n}\n' "$2" > "$1/crates/planted/src/lib.rs"
}

plant_unregistered() { plant_search_under "$1" ''; }

plant_pinned() {
  plant_search_under "$1" '// any-climb: pin — a_later_rung_answers'
  printf '#[cfg(test)]\nmod rows {\n    /// A later rung answers.\n    #[test]\n    #[ignore]\n    fn a_later_rung_answers() {}\n}\n' >> "$1/crates/planted/src/lib.rs"
}

plant_pin_gone() { plant_search_under "$1" '// any-climb: pin — no_such_test'; }
plant_pin_not_a_test() { plant_search_under "$1" '// any-climb: pin — search'; }
plant_on_a_row() { plant_search_under "$1" '// any-climb: row — carrier'; }
plant_row_gone() { plant_search_under "$1" '// any-climb: row — no-such-row'; }
plant_unknown_class() { plant_search_under "$1" '// any-climb: hope — carrier'; }
plant_proved() { plant_search_under "$1" '// any-climb: proof — ordered: a kept rung is never followed by an answer.'; }
plant_proof_unstated() { plant_search_under "$1" '// any-climb: proof'; }

plant_second_unmarked() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn search() {\n    // any-climb: row — carrier\n    climb(Answering::Any, xs, f);\n    climb(Answering::Any, ys, g);\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_differing_unregistered() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn mixed() {\n    match climb_differing(xs, f, g) {}\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_differing_with_its_types_named() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn mixed() {\n    match climb_differing::<T, _, _>(xs, f, g) {}\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_differing_on_a_row() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn mixed() {\n    // any-climb: row — carrier\n    match climb_differing(xs, f, g) {}\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows { fn f() { climb(Answering::Any, xs, g); } }\n' > "$1/crates/planted/src/lib.rs"
}

plant_stale_marker() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn gone() {\n    // any-climb: row — carrier\n    let x = 1;\n}\n' > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="an Any ladder is unmarked or its marker names nothing"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_unregistered
  gate_selftest_case "$want" plant_pin_gone
  gate_selftest_case "$want" plant_pin_not_a_test
  gate_selftest_case "$want" plant_second_unmarked
  gate_selftest_case "$want" plant_row_gone
  gate_selftest_case "$want" plant_unknown_class
  gate_selftest_case "$want" plant_stale_marker
  gate_selftest_case "$want" plant_differing_unregistered
  gate_selftest_case "$want" plant_differing_with_its_types_named
  gate_selftest_case "$want" plant_proof_unstated
  gate_selftest_passes "a ladder with its proof stated" plant_proved
  gate_selftest_passes "a differing ladder on a row" plant_differing_on_a_row
  gate_selftest_passes "a pinned ladder" plant_pinned
  gate_selftest_passes "a ladder on a row" plant_on_a_row
  gate_selftest_passes "a ladder in a test module" plant_in_a_test_module
  printf '%s selftest OK: passes a clean tree, a pinned ladder, one on a row, one with its proof stated and one in a test module; fires on an unmarked ladder, a pin or row that names nothing, a pin that names a fn that is no test, a second ladder under no marker of its own, an unknown class, a marker with no ladder under it, a call of an entry point that takes no Answering (read off ladder.rs) left unmarked, with its types named or not, a proof with no reason, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
