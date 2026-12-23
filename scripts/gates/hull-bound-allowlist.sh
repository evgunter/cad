#!/usr/bin/env bash
# hull-bound-allowlist.sh — a margin is marked a bound over a stretch
# (`Margin::hull_bound`, `Levered::first_hull_bound`) at the registered
# sites only, counted per file.
#
# WHY. The mark gives up two things: at `Sym` a zero is not asked for a
# proof, and the contradiction instrument does not ask about a definite
# sign (`geom_core::sym::contradiction`, `Report::hull_bounds`). It is
# right only for an end of a hull that no point of the stretch passes, on
# the side the verdict uses, which no type can check. So the sites are a
# list a reviewer reads, each file's entry saying what its bounds bound.
#
# EXEMPT: the two definitions, and `reach.rs`'s one call, which marks a
# `Levered` its caller marked.
#
# WHAT IT CANNOT SEE: whether a site's reading is such a bound, a call
# reached through a macro, and one moved within a registered file or added
# beside one removed.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/hull-bound-allowlist.counts
CALL_RE='(\.|::)[[:space:]]*(first_)?hull_bound([^[:alnum:]_]|$)'
EXEMPT_RE='^crates/(geom-core/src/predicate|geom-brep/src/reach)\.rs:'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the hull-bound register"
  gate_production_sources
  local live want diff
  live=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" \
    | gate_grep -E "$CALL_RE" | gate_grep -vE "$EXEMPT_RE" \
    | gate_record_file | sort | uniq -c | awk '{ print $2, $1 }')
  want=$(awk '!/^[[:space:]]*(#|$)/ { print $1, $2 }' "$REGISTER" | sort)
  diff=$(diff <(printf '%s\n' "$live" | sed '/^$/d' | sort) <(printf '%s\n' "$want" | sed '/^$/d') || true)
  if [ -n "$diff" ]; then
    printf '%s\n' "$diff"
    gate_error "margins marked as hull bounds differ from $REGISTER ('<' is the tree, '>' the register): show there that the reading is an end of a hull no point of the stretch passes, on the side its verdict uses, or decide it as a value"
    exit 1
  fi
  gate_ok "every margin marked a hull bound is registered"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates"
  printf '# none\n' > "$1/$REGISTER"
}

plant() {
  mkdir -p "$1/crates/planted/src"
  printf '%s\n' "$2" > "$1/crates/planted/src/lib.rs"
}

plant_margin() { plant "$1" 'pub fn f(x: f64) { decide(Margin::of(x).hull_bound()); }'; }
plant_levered() { plant "$1" 'pub fn f(x: f64) { decide(Levered::first_hull_bound(x)); }'; }
plant_a_path() { plant "$1" 'pub fn f(x: Option<Margin<f64>>) { x.map(Margin::hull_bound); }'; }
plant_in_a_comment() { plant "$1" '// Margin::of(x).hull_bound()'; }
plant_in_a_test_module() {
  plant "$1" '#[cfg(test)] mod rows { fn f(x: f64) { decide(Margin::of(x).hull_bound()); } }'
}
plant_registered() {
  plant_margin "$1"
  printf 'crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}
plant_stale_entry() { printf 'crates/clean/src/lib.rs 1\n' >> "$1/$REGISTER"; }

gate_selftest() {
  local want="margins marked as hull bounds differ"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_margin
  gate_selftest_case "$want" plant_levered
  gate_selftest_case "$want" plant_a_path
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_passes "a registered site" plant_registered
  gate_selftest_passes "a site in a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_passes "a site named only in a comment" plant_in_a_comment
  printf '%s selftest OK: passes a clean tree, a registered site, a test module and a comment; fires on an unregistered margin, reading and path, and a stale entry, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
