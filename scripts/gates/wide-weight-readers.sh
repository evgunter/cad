#!/usr/bin/env bash
# wide-weight-readers.sh — who reads a carrier's weights at the scalar
# they are held in, and what each does with one that is no number. ONE
# home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (C6, `crates/geom-brep/README.md`: a weight may be an
# interval). `held_weights()` hands out plain scalars, so nothing in its
# type stops a reader from taking one end of a bracket for the weight, or
# two equal brackets for one weight, which they are not shown to be. The
# other doors do stop it: `weights()` is on an `f64` carrier alone,
# `point_weights()` and `constant_weight()` answer `None` at a weight that
# is no number, and `certified_weights()` hands out enclosures, whose ends
# are asked for by name. So each production file that calls
# `held_weights()` is in the register beside this gate, with the number of
# calls and one line on what it does with a wide weight. A new call raises
# its file's count and is red until its line is read again.
#
# WHAT IT CANNOT SEE: whether the line is true, a swap of one call for
# another within a file, and a slice handed on to another file. Those are
# held in review.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/wide-weight-readers.counts
CALL_RE='(^|[^A-Za-z0-9_])held_weights([^A-Za-z0-9_]|$)'
DEFINITION_RE='(^|[^A-Za-z0-9_])fn[[:space:]]+held_weights[^A-Za-z0-9_]'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the register of who reads held weights"
  gate_production_sources
  local view live want diff bare
  view=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}")
  live=$(printf '%s\n' "$view" | gate_grep -E "$CALL_RE" | gate_grep -vE "$DEFINITION_RE" \
    | gate_record_file | sort | uniq -c | awk '{ print $2, $1 }')
  want=$(awk '!/^[[:space:]]*(#|$)/ { print $1, $2 }' "$REGISTER" | sort)
  diff=$(diff <(printf '%s\n' "$live" | sed '/^$/d' | sort) <(printf '%s\n' "$want" | sed '/^$/d') || true)
  if [ -n "$diff" ]; then
    printf '%s\n' "$diff"
    gate_error "the readers of held weights differ from $REGISTER ('<' is the tree, '>' the register): a held weight may be an interval, so say in the file's line what it does with one, or read point_weights(), which answers None there, or certified_weights()"
    exit 1
  fi
  bare=$(awk '!/^[[:space:]]*(#|$)/ && NF < 5' "$REGISTER")
  if [ -n "$bare" ]; then
    printf '%s\n' "$bare"
    gate_error "a register row with no line on what its file does with a weight that is an interval"
    exit 1
  fi
  gate_ok "every production file that reads held weights says what it does with one that is an interval"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates"
  printf '# none\n' > "$1/$REGISTER"
}

plant() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn w(c: &C) -> f64 { c.held_weights()[0].lo() }\n' > "$1/crates/planted/src/lib.rs"
}

plant_second_call() {
  plant "$1"
  printf 'pub fn v(c: &C) -> f64 { c.held_weights()[1].lo() }\n' >> "$1/crates/planted/src/lib.rs"
  printf 'crates/planted/src/lib.rs 1 products and sums alone\n' >> "$1/$REGISTER"
}

plant_stale_row() {
  printf 'crates/clean/src/lib.rs 1 products and sums alone\n' >> "$1/$REGISTER"
}

plant_row_with_no_line() {
  plant "$1"
  printf 'crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}

plant_registered() {
  plant "$1"
  printf 'crates/planted/src/lib.rs 1 products and sums alone\n' >> "$1/$REGISTER"
}

plant_definition_and_prose() {
  mkdir -p "$1/crates/planted/src"
  printf '/// `held_weights()`\npub fn held_weights(&self) -> &[T] { &self.w }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows {\n    fn w(c: &C) -> f64 { c.held_weights()[0].lo() }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="the readers of held weights differ"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant
  gate_selftest_case "$want" plant_second_call
  gate_selftest_case "$want" plant_stale_row
  gate_selftest_case "a register row with no line" plant_row_with_no_line
  gate_selftest_passes "a registered reader" plant_registered
  gate_selftest_passes "the accessor's own definition, and prose" plant_definition_and_prose
  gate_selftest_passes "a reader in a #[cfg(test)] module" plant_in_a_test_module
  printf '%s selftest OK: passes a clean tree, a registered reader, the definition and a test module; fires on an unregistered reader, on a second call in a registered file, on a row the tree no longer carries and on a row that says nothing, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
