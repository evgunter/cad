#!/usr/bin/env bash
# rounded-bound-reads.sh — a production read of a field named `error`
# outside `geom-core` is registered, per file.
#
# WHY. A `geom_core::running::Rounded`'s bound is propagated, scaled and
# combined by the doors of its home (`running`: its arithmetic,
# `magnitude`, `room`, `lower_end`/`upper_end`, `with_charge`, `abs`,
# `scaled`, `summed_bound`, `widest_bound`, `weighted_bound`, `box_drift`,
# `euclidean`), and a site that reads `.error` into its own `f64` or `T`
# arithmetic writes that logic a second time, uncharged and unreviewed by
# the home (`crates/geom-core/README.md`, "Float rounding"). Rust cannot
# keep the field to the home without a constructor door every voucher of
# a bound would spell instead, so this gate holds the residue: a new
# read has to be registered here, beside why it is not a combination a
# door should carry.
#
# THE SCAN is every production `.rs` under `crates/*/src` but
# `crates/geom-core/` (test-only mounts and `#[cfg(test)]` blocks
# skipped, comments and string literals stripped), for `.error` not
# followed by an identifier character or a call's `(`, each read on a
# line counted. It cannot tell a
# `Rounded`'s field from another type's (`BooleanError`, a refusal's
# `error`, `LoopWalk`'s area bound), so every file that reads one is
# registered, with the kind of its reads:
#
#   size   a `Rounded`'s bound read whole as a size, handed to a reader
#          whose other callers' spreads are not `Rounded`s (a meter's
#          resolution, a spread's two readings), and combined with
#          nothing;
#   other  another type's field named `error`; no `Rounded` is read;
#   mutant a planted mutant's deliberately wrong bound
#          (test support compiled into the library).
#
# WHAT IT CANNOT SEE: a bound read through any other spelling — a
# `Rounded` destructured (`let Rounded { value, error } = …`), a bound
# read through a door and then combined by hand (`Tracked::rounding`,
# `magnitude() − value`), or a `Rounded` built from a bound formed by
# hand (`Rounded { value, error: … }`, the bare-rounding gate's
# subject). It counts per file, so a read moved within a registered
# file, or one added beside one removed, passes.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/rounded-bound-reads.counts
READ_RE='\.error([^[:alnum:]_(]|$)'
EXEMPT_RE='^crates/geom-core/'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the bound-read register"
  gate_production_sources
  local view live want diff
  view=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}")
  live=$(printf '%s\n' "$view" | gate_grep -E "$READ_RE" | gate_grep -vE "$EXEMPT_RE" \
    | gate_record_awk '
      gate_record_split($0) {
        n = gsub(/\.error([^[:alnum:]_(]|$)/, "", GR_TEXT)
        for (i = 0; i < n; i++) print GR_FILE
      }' | sort | uniq -c | awk '{ print $2, $1 }')
  want=$(awk '!/^[[:space:]]*(#|$)/ { print $1, $2 }' "$REGISTER" | sort)
  diff=$(diff <(printf '%s\n' "$live" | sed '/^$/d' | sort) <(printf '%s\n' "$want" | sed '/^$/d') || true)
  if [ -n "$diff" ]; then
    printf '%s\n' "$diff"
    gate_error "production reads of a field named error differ from $REGISTER ('<' is the tree, '>' the register): carry a Rounded's bound through a door of geom_core::running (add one there if none fits), or register the file with the kind of its reads"
    exit 1
  fi
  gate_ok "every production read of a field named error outside geom-core is registered"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates"
  printf '# none\n' > "$1/$REGISTER"
}

plant_unregistered() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(a: Rounded<f64>, b: Rounded<f64>) -> f64 { a.error + b.error }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_at_line_end() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(a: Rounded<f64>) -> f64 {\n    a\n        .error\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_stale_entry() {
  printf 'crates/clean/src/lib.rs 1 size\n' >> "$1/$REGISTER"
}

plant_registered() {
  plant_unregistered "$1"
  printf 'crates/planted/src/lib.rs 2 size\n' >> "$1/$REGISTER"
}

plant_in_the_home() {
  mkdir -p "$1/crates/geom-core/src"
  printf 'pub fn f(a: Rounded<f64>) -> f64 { a.error }\n' > "$1/crates/geom-core/src/running.rs"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows { fn f(a: Rounded<f64>) -> f64 { a.error } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_a_method_and_a_longer_name() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(w: &Walk) -> f64 { w.error() + w.error_bound }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_comment() {
  mkdir -p "$1/crates/planted/src"
  printf '// read it raw: a.error + b.error\npub fn f() {}\n' > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="production reads of a field named error differ"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_unregistered
  gate_selftest_case "$want" plant_at_line_end
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_passes "a registered read" plant_registered
  gate_selftest_passes "a read inside the home" plant_in_the_home
  gate_selftest_passes "a read inside a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_passes "a method call and a longer field name" plant_a_method_and_a_longer_name
  gate_selftest_passes "a read named only in a comment" plant_in_a_comment
  printf '%s selftest OK: passes a clean tree, a registered read, the home, a test module, a method call, a longer name and a comment; fires on an unregistered read, one at a line end and a stale entry, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
