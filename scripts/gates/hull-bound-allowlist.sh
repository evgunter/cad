#!/usr/bin/env bash
# hull-bound-allowlist.sh — a margin is marked a bound over a stretch
# (`Margin::hull_bound`, `Levered::first_hull_bound`) at the registered
# sites only, their calls counted per file.
#
# WHY. The mark gives up two things: at `Sym` the identity test is not
# asked of the margin, and the contradiction instrument does not ask about a definite
# sign (`geom_core::sym::contradiction`, `Report::hull_bounds`). It is
# right only for an end of a hull that no point of the stretch passes, on
# the side the verdict uses, or for an exact value, which bounds itself, where
# the proof of its zero is not wanted. No type can check either. So the sites are a
# list a reviewer reads, each file's entry saying what its bounds bound.
#
# NO FILE IS EXEMPT. A definition is no call, and `reach.rs`'s one call,
# which marks a `Levered` its caller marked, is registered as the rest.
#
# WHAT IT CANNOT SEE: whether a site's reading is such a bound; a call
# written by a macro from pieces of the name; a call moved within a
# registered file, or added beside one removed; another function that
# marks what it is handed, whose own call is registered and whose callers
# are not; and a scalar decided as a bound with no margin
# (`Decide::hull_bound_within`), which `raw-sign-within.sh` holds.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/hull-bound-allowlist.counts
CALL_RE='(\.|::)[[:space:]]*(first_)?hull_bound([^[:alnum:]_]|$)'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the hull-bound register"
  gate_production_sources
  local live want diff
  live=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" \
    | gate_grep -E "$CALL_RE" \
    | CALL_RE="$CALL_RE" awk '{ f = $0; sub(/:.*/, "", f); n[f] += gsub(ENVIRON["CALL_RE"], "&") }
        END { for (f in n) print f, n[f] }')
  want=$(awk '!/^[[:space:]]*(#|$)/ { print $1, $2 }' "$REGISTER" | sort)
  diff=$(diff <(printf '%s\n' "$live" | sed '/^$/d' | sort) <(printf '%s\n' "$want" | sed '/^$/d') || true)
  if [ -n "$diff" ]; then
    printf '%s\n' "$diff"
    gate_error "margins marked as hull bounds differ from $REGISTER ('<' is the tree, '>' the register): show there that the reading is an end of a hull no point of the stretch passes, on the side its verdict uses, or an exact value whose zero needs no proof, or decide it as a value"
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
plant_two_on_a_registered_line() {
  plant "$1" 'pub fn f(a: M, b: M) { pair(a.hull_bound(), b.hull_bound()); }'
  printf 'crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}
plant_in_reach() {
  mkdir -p "$1/crates/geom-brep/src"
  printf 'pub fn f(a: M) { a.hull_bound(); }\n' > "$1/crates/geom-brep/src/reach.rs"
}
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
  gate_selftest_case "$want" plant_two_on_a_registered_line
  gate_selftest_case "$want" plant_in_reach
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_passes "a registered site" plant_registered
  gate_selftest_passes "a site in a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_passes "a site named only in a comment" plant_in_a_comment
  printf '%s selftest OK: passes a clean tree, a registered site, a test module and a comment; fires on an unregistered margin, reading and path, a second call on a registered line, one in reach.rs, and a stale entry, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
