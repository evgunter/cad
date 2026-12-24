#!/usr/bin/env bash
# escalation-discards.sh — every production arm that passes over a
# refusal unread carries, at its site, why it is no search's kept
# reading. ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# THE INVARIANT. A search that reads candidates until one decides and
# drops each one the band does not decide (`Ok(Sign::Zero) | Err(_) =>
# continue`) refuses, where none decides, with a cause that is not the
# reading that stopped it: `splitting::finish::whole_body_side` refused
# every curved edge in band as a corrupt body. The rule is stated once,
# in `geom_core::ladder::climb`, which keeps what it passes over, ranks
# it (`ladder::Evidence`) and owns the recording. This gate makes the
# hand-rolled spelling visible: a new arm of the shape reds until it
# says why it is not a search's kept reading.
#
# THE MARKER (`scripts/gates/README.md`, "What a census compares the tree
# against"): each arm carries, on its line or on the comment lines above
# it in the same statement,
#
#     // discard: CLASS — WHY
#
# read by `site_markers.py`. The CLASSES:
#   `not-a-search` the refusal passed over is no search's reading (a
#                  structure choice a later certificate reads, a fall
#                  through to checks that read the same thing, a
#                  detector's posture), and WHY says which;
#   `hand-rolled`  a search that drops what it passes over: debt, and the
#                  first line of WHY names the `work/` row that ports it.
# The gate reds on an unmarked arm, an unknown class, an empty WHY, a
# `hand-rolled` WHY whose first line names no `work/` row, and a marker
# no arm's walk reaches. There is no table and no count.
#
# WHAT IS READ: production sources (`crates/*/src`, less test-only mounts
# and `#[cfg(test)]` items), in the code view (comments and literals
# blanked), for an arm on one line whose pattern holds `Err(_)` (first in
# an or-pattern or after `|`) and whose body is `continue`, `break`, `{}`
# or `()`: the arm a search moves on by.
#
# WHAT IT CANNOT SEE, each a pass where a discard exists:
#   * a binding dropped by name (`Err(_e) => continue`, `Err(..) => {}`);
#   * a catch-all (`_ => continue`) after the decided arms;
#   * an arm whose body is on the next line;
#   * `.ok()`, `if let Ok(..)` and `matches!(.., Ok(..))` reads that never
#     name the error;
#   * a VALUE discard, `Ok(Sign::Zero) | Err(_) => None` or `=> false`:
#     the refusal leaves as "nothing found" rather than moving the loop on.
#     About two dozen production arms have this shape; they are listed with
#     the row `work/standing/value-discards-read-a-refusal-as-nothing-found.md`
#     rather than marked here, because whether each is a search's kept
#     reading depends on what its caller does with `None`.
# Those shapes also carry legitimate reads too often for a line grep to
# tell apart, so they are a reviewer's.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

DISCARD_RE='Err\(_\)([[:space:]]*\|[^=]*)?[[:space:]]*=>[[:space:]]*(continue|break|\(\)|\{[[:space:]]*\})'
MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
MARKER="'// discard: CLASS — WHY'"
CLASSES_RE='^(not-a-search|hand-rolled)$'

gate() {
  gate_require_crate_sources
  gate_production_sources
  local lines=$GATE_VIEW_FILE.discard-lines sites=$GATE_VIEW_FILE.discard-sites files=$GATE_VIEW_FILE.discard-files
  printf '%s\n' "${GATE_PRODUCTION_FILES[@]}" > "$files"
  gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" > "$lines"
  # Each arm as a `site_markers.py` SITES record: the file, the line, the
  # word `Err`, its ordinal 1, and the line's text.
  gate_grep -E "$DISCARD_RE" < "$lines" | gate_record_awk '
    gate_record_split($0) { t = GR_TEXT; gsub(/\t/, " ", t); print GR_FILE "\t" GR_LINE "\tErr\t1\t" t }' > "$sites"
  local marked status=0
  marked=$(python3 -I "$MARKERS" discard "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // discard: CLASS — WHY)"; next }
    NF >= 4 {
      if ($3 == "-") print "UNMARKED " $2
      else if ($3 !~ OK) print "CLASS " $2 ": class " $3 " (not-a-search or hand-rolled)"
      else if ($4 ~ /^[ \t]*$/) print "CLASS " $2 ": " $3 " with no reason"
      else if ($3 == "hand-rolled" && $4 !~ /work\//) print "CLASS " $2 ": hand-rolled names no work/ row that ports it"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "an arm passes over a refusal unread with no marker (above): port the search to geom_core::ladder::climb, or mark the arm $MARKER on its line or above it in the same statement, saying why it is no search's kept reading"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a discard marker has an unknown class, no reason, or does not parse (above): it is $MARKER, the class not-a-search or hand-rolled, and a hand-rolled one names the work/ row that ports it"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a discard marker covers no discarding arm (above; the walk up from every arm stops before it, or its arm is gone): remove it with the arm it was about, or move it into that arm's statement"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every production arm that passes over a refusal unread is marked with why ($(wc -l < "$sites") arms)"
}

plant_unregistered() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[Result<u8, ()>]) { for r in v { match r { Ok(_) => {}\n Err(_) => continue, } } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_stale_marker() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(x: u8) -> u8 {\n    // discard: not-a-search — an arm that went\n    x\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

# One arm of a search, behind TEXT on the line above it (a marker, or
# nothing).
plant_arm_under() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[Result<u8, ()>]) { for r in v { match r { Ok(_) => {}\n %s\n Err(_) => continue, } } }\n' "$2" \
    > "$1/crates/planted/src/lib.rs"
}

plant_marked() { plant_arm_under "$1" '// discard: not-a-search — every r is read again below'; }
plant_unknown_class() { plant_arm_under "$1" '// discard: fine — no such class'; }
plant_hand_rolled_naming_no_row() { plant_arm_under "$1" '// discard: hand-rolled — to be ported some day'; }

plant_marked_on_its_line() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[Result<u8, ()>]) { for r in v { match r { Ok(_) => {}\n Err(_) => continue, // discard: not-a-search — every r is read again below\n } } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_err_first_in_an_or_pattern() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[Result<u8, ()>]) { for r in v { match r { Ok(1) => {}\n Err(_) | Ok(_) => (), } } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows { fn f(r: Result<u8, ()>) { match r { Ok(_) => {}\n Err(_) => {} } } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="with no marker"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_unregistered
  gate_selftest_case "covers no discarding arm" plant_stale_marker
  gate_selftest_case "has an unknown class" plant_unknown_class
  gate_selftest_case "has an unknown class" plant_hand_rolled_naming_no_row
  gate_selftest_case "$want" plant_err_first_in_an_or_pattern
  gate_selftest_passes "a marked discard" plant_marked
  gate_selftest_passes "a discard marked on its own line" plant_marked_on_its_line
  gate_selftest_passes "a discard inside a #[cfg(test)] module" plant_in_a_test_module
  printf '%s selftest OK: passes a clean tree, a marked discard (above it or on its line) and one in a test module; fires on an unmarked discard, on one whose `Err(_)` leads an or-pattern into `()`, on a marker with no arm, an unknown class and a hand-rolled marker naming no row, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
