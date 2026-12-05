#!/usr/bin/env bash
# rounded-bound-reads.sh — every production exit of a rounding bound
# from its home outside `geom-core` is registered, per file and kind.
#
# WHY. A `geom_core::running::Rounded`'s bound is propagated, scaled and
# combined by its home (`running`), and a site that takes the bound out
# as a bare `f64` or `T` and combines it in its own arithmetic writes
# that logic a second time, unreviewed by the home
# (`crates/geom-core/README.md`, "Float rounding"). Two spellings take it
# out: a read of the field, `.error`, and a call of one of the home's
# doors that hand back a bound as a scalar (`BOUND_DOORS` below, each
# checked to be declared in `running`, and `FirstHarmonic::noise`, which
# hands on `widest_bound`'s). Until the bound leaves the home as a type
# whose arithmetic the home owns
# (`work/oneround/a-rounding-bound-leaves-its-home-as-a-bare-scalar.md`),
# each exit is registered here with what combines it next.
#
# THE SCAN is every production `.rs` under `crates/*/src` but
# `crates/geom-core/` (test-only mounts and `#[cfg(test)]` blocks
# skipped, comments and string literals stripped), for `.error` not
# followed by an identifier character or a call's `(`, and for a call of
# a bound door or of `.noise()`, each occurrence counted. A file's
# occurrences equal the sum of its register entries.
#
# THE REGISTER, one entry per (file, kind): file, kind, count, and for
# `door` and `size` the note of what combines the bound next. The kinds
# are a closed set; an unknown or missing kind, or a `door` or `size`
# entry with no note, reds:
#
#   door   a bound door's call, the bound handed back bare;
#   size   a `Rounded`'s bound read whole as a size, into a meter on the
#          bound alone;
#   other  another type's field named `error`, or another type's
#          `noise()`; no `Rounded` is read;
#   mutant a planted mutant's deliberately wrong bound (test support
#          compiled into the library).
#
# WHAT IT CANNOT SEE: a bound read through any other spelling — a
# `Rounded` destructured (`let Rounded { value, error } = …`), a bound
# read through a door this gate does not list and then combined by hand
# (`Tracked::rounding`, `magnitude() − value`, `upper_end() −
# lower_end()`), a `Rounded` built from a bound formed by hand
# (`Rounded { value, error: … }`, the bare-rounding gate's subject), and
# any file outside `crates/*/src` (`demos/`, `tools/`, `benches/`,
# `interval-transcendentals/`). It cannot tell a `Rounded`'s field from
# another type's: the kind is the register's word. It counts per file,
# so an exit moved within a registered file, or one added beside one
# removed, passes.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/rounded-bound-reads.counts
HOME_FILE=crates/geom-core/src/running.rs
BOUND_DOORS='summed_bound|widest_bound|weighted_bound|box_drift|euclidean|net_drift'
EXIT_RE="\.error([^[:alnum:]_(]|\$)|(^|[^[:alnum:]_])(${BOUND_DOORS})[[:space:]]*\(|\.noise[[:space:]]*\([[:space:]]*\)"
EXEMPT_RE='^crates/geom-core/'
KINDS='door|size|other|mutant'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the bound-exit register"
  local door
  for door in ${BOUND_DOORS//|/ }; do
    if ! awk -v d="$door" '$0 ~ ("pub fn " d "[<(]") { f = 1 } END { exit !f }' "$HOME_FILE" 2>/dev/null; then
      gate_error "the bound door $door is not declared in $HOME_FILE: rename it in BOUND_DOORS, or drop it"
      exit 1
    fi
  done
  local bad
  bad=$(awk -v K="^(${KINDS})\$" '
    /^[[:space:]]*(#|$)/ { next }
    $2 !~ K { print "unknown kind: " $0; next }
    $3 !~ /^[0-9]+$/ { print "no count: " $0; next }
    ($2 == "door" || $2 == "size") && NF < 4 { print "no note: " $0 }
  ' "$REGISTER")
  if [ -n "$bad" ]; then
    printf '%s\n' "$bad"
    gate_error "$REGISTER: every entry is file, kind (one of ${KINDS//|/, }), count, and a note of what combines it next for door and size"
    exit 1
  fi
  gate_production_sources
  local view live want diff
  view=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}")
  live=$(printf '%s\n' "$view" | gate_grep -E "$EXIT_RE" | gate_grep -vE "$EXEMPT_RE" \
    | gate_record_awk -v D="$BOUND_DOORS" '
      gate_record_split($0) {
        t = GR_TEXT
        n = gsub(/\.error([^[:alnum:]_(]|$)/, "", t)
        n += gsub("(^|[^[:alnum:]_])(" D ")[[:space:]]*\\(", "", t)
        n += gsub(/\.noise[[:space:]]*\([[:space:]]*\)/, "", t)
        for (i = 0; i < n; i++) print GR_FILE
      }' | sort | uniq -c | awk '{ print $2, $1 }')
  want=$(awk '!/^[[:space:]]*(#|$)/ { n[$1] += $3 } END { for (f in n) print f, n[f] }' "$REGISTER" | sort)
  diff=$(diff <(printf '%s\n' "$live" | sed '/^$/d' | sort) <(printf '%s\n' "$want" | sed '/^$/d') || true)
  if [ -n "$diff" ]; then
    printf '%s\n' "$diff"
    gate_error "production exits of a rounding bound differ from $REGISTER ('<' is the tree, '>' the register): carry the bound through a door of geom_core::running that takes what the site does with it, or register the file's exits with their kind and what combines them next"
    exit 1
  fi
  gate_ok "every production exit of a rounding bound outside geom-core is registered"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates" "$1/crates/geom-core/src"
  printf '# none\n' > "$1/$REGISTER"
  local door
  for door in ${BOUND_DOORS//|/ }; do
    printf 'pub fn %s<T>(x: T) -> T { x }\n' "$door"
  done > "$1/$HOME_FILE"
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

plant_a_door_call() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(a: Rounded<f64>, h: &H) -> f64 { 0.5 * running::widest_bound([a]) + h.noise() }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_stale_entry() {
  printf 'crates/clean/src/lib.rs size 1 a meter\n' >> "$1/$REGISTER"
}

plant_registered() {
  plant_unregistered "$1"
  printf 'crates/planted/src/lib.rs size 2 two meters\n' >> "$1/$REGISTER"
}

plant_registered_in_two_kinds() {
  plant_a_door_call "$1"
  printf 'crates/planted/src/lib.rs door 1 halved\ncrates/planted/src/lib.rs other 1\n' >> "$1/$REGISTER"
}

plant_an_unknown_kind() {
  plant_unregistered "$1"
  printf 'crates/planted/src/lib.rs banana 2\n' >> "$1/$REGISTER"
}

plant_a_missing_kind() {
  plant_unregistered "$1"
  printf 'crates/planted/src/lib.rs 2\n' >> "$1/$REGISTER"
}

plant_a_door_without_a_note() {
  plant_a_door_call "$1"
  printf 'crates/planted/src/lib.rs door 2\n' >> "$1/$REGISTER"
}

plant_a_door_gone_from_the_home() {
  printf 'pub fn summed_bound<T>(x: T) -> T { x }\n' > "$1/$HOME_FILE"
}

plant_in_the_home() {
  printf 'pub fn f(a: Rounded<f64>) -> f64 { a.error + widest_bound([a]) }\n' >> "$1/$HOME_FILE"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows { fn f(a: Rounded<f64>) -> f64 { a.error + summed_bound([a]) } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_a_method_and_a_longer_name() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(w: &Walk) -> f64 { w.error() + w.error_bound + w.noise_reading() + my_euclidean(1.0) }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_comment() {
  mkdir -p "$1/crates/planted/src"
  printf '// read it raw: a.error + summed_bound([b])\npub fn f() {}\n' > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="production exits of a rounding bound differ"
  local form="every entry is file, kind"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_unregistered
  gate_selftest_case "$want" plant_at_line_end
  gate_selftest_case "$want" plant_a_door_call
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_case "$form" plant_an_unknown_kind
  gate_selftest_case "$form" plant_a_missing_kind
  gate_selftest_case "$form" plant_a_door_without_a_note
  gate_selftest_case "is not declared in" plant_a_door_gone_from_the_home
  gate_selftest_passes "a registered read" plant_registered
  gate_selftest_passes "a file registered in two kinds" plant_registered_in_two_kinds
  gate_selftest_passes "an exit inside the home" plant_in_the_home
  gate_selftest_passes "an exit inside a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_passes "a method call and longer names" plant_a_method_and_a_longer_name
  gate_selftest_passes "an exit named only in a comment" plant_in_a_comment
  printf '%s selftest OK: passes a clean tree, a registered read, a file in two kinds, the home, a test module, longer names and a comment; fires on an unregistered read, one at a line end, a door call, a stale entry, an unknown or missing kind, a door with no note and a door gone from the home, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
