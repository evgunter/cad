#!/usr/bin/env bash
# holdings-one-reader.sh — outside topo, no source reads a boolean's face
# fragment rows. ONE home; ci.yml's `lint` job runs every gate in this
# directory.
#
# `BooleanNaming::face_fragments_a` and `_b` state which operand face a KEY
# was cut from. That is not which operand face the region holds area of: a
# piece of a merged face that was parted takes its key from the face that the
# merge kept, and can lie in another. The one reader of what a face holds is
# `topo::Holdings`, over `topo::FaceDescent::held`
# (crates/topo/src/boolean/descent.rs).
#
# WHAT FIRES IT: a field read, `.face_fragments_a` or `.face_fragments_b`, in
# any crate's src but topo's. A struct literal that writes the rows is no read
# (a fixture's hand-built record). WHAT IT CANNOT SEE: the rows bound by a
# pattern, and a reader that chases `graft_faces` by hand.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

HOME_FILE=crates/topo/src/boolean/descent.rs
HOME_SUBJECT='the one reader of the operand faces a boolean face is made of'

gate() {
  gate_require_crate_sources
  gate_require_homes "$HOME_SUBJECT" "$HOME_FILE"
  local hits
  hits=$(gate_rust_code "${GATE_SOURCE_FILES[@]}" \
    | gate_grep -E '\.face_fragments_[ab]\b' \
    | gate_grep -vE '^crates/topo/src/')
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    gate_error "a fragment row read outside topo: ask topo::Holdings what a face holds"
    exit 1
  fi
  gate_ok "no fragment row is read outside topo"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/${HOME_FILE%/*}"
  printf 'pub fn root(n: &Naming, f: u32) -> u32 { n.face_fragments_a.root(f) }\n' \
    > "$1/$HOME_FILE"
}

plant() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn root(n: &Naming, f: u32) -> u32 { n.face_fragments_b.root(f) }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_written_and_prose() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '//! A reader of n.face_fragments_a would be wrong here.\n'
    printf 'pub fn made(rows: Rows) -> Naming { Naming { face_fragments_a: rows } }\n'
  } > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="a fragment row read outside topo"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant
  gate_selftest_passes "the rows written in a literal, and named in prose" plant_written_and_prose
  gate_selftest_homes --subject "$HOME_SUBJECT" "$HOME_FILE"
  printf '%s selftest OK: passes the reader itself, a literal and prose; fires on a read in another crate; stays RED when `grep` cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
