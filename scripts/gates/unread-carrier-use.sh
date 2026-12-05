#!/usr/bin/env bash
# unread-carrier-use.sh — counts the production sites of the one
# reading-less one-carrier mint, `OneCarrierGlue::given_unread`
# (`crates/topo/src/boolean/carrier_pair/verdict.rs`). ONE home; ci.yml's
# `lint` job runs every gate in this directory.
#
# THE RULE it serves (`docs/DESIGN.md` `[coincidence.door]`: "a verdict
# decided from values moves only the faces it was read over"): what acts
# on two faces as one carrier takes a use of a verdict the face-pair door
# read over them, checked by keys (`SameCarrier::used_on`). A pair an
# n-ary fold step is given has no such verdict in the step; the glue
# records it as `OneCarrierGlue::given_unread`, whose uses restate its
# orientation on whatever faces they are asked for.
#
# WHAT VISIBILITY FENCES, AND WHAT IS LEFT TO THIS GATE. The record's
# variants are private to `verdict.rs`, so `given_unread` is the only way
# any code builds a reading-less record, and the restatement itself lives
# inside it. What visibility cannot fence is who calls `given_unread`
# inside the Boolean engine: every mention of the name in production code
# but its definition is counted per file at THE PINS
# (`unread-carrier-use.counts`). A new site reds until it is registered
# with why no reading backs it; a count that falls reds until lowered.
#
# WHAT THE MATCHER SEES: the token `given_unread` on the code view
# (comments and strings stripped), in any spelling that names it: a call,
# a turbofish, a qualified path (`<OneCarrierGlue<T>>::given_unread`), the
# function as a value (`.map(OneCarrierGlue::given_unread)`), a binding of
# it (`let f = OneCarrierGlue::given_unread;`), a line wrapped anywhere
# around it. An associated function cannot be imported, so no `use`
# renames it. WHAT IT CANNOT SEE: a second use of a function value bound
# once (the binding is counted, its calls are not); a call in a
# `#[cfg(test)]` item, which is no production site.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/unread-carrier-use.counts
SITE_RE='(^|[^[:alnum:]_])given_unread([^[:alnum:]_]|$)'
DEFINITION_RE='fn[[:space:]]+given_unread([^[:alnum:]_]|$)'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the reading-less one-carrier register"
  gate_production_sources
  local view
  view=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}")
  local live want
  live=$(printf '%s\n' "$view" | gate_grep -E "$SITE_RE" | { grep -vE "$DEFINITION_RE" || true; } \
    | gate_record_file | sort | uniq -c | awk '{ print $2, $1 }')
  want=$(awk '!/^[[:space:]]*(#|$)/ { print $1, $2 }' "$REGISTER" | sort)
  local diff
  diff=$(diff <(printf '%s\n' "$live" | sed '/^$/d' | sort) <(printf '%s\n' "$want" | sed '/^$/d') || true)
  if [ -n "$diff" ]; then
    printf '%s\n' "$diff"
    gate_error "reading-less one-carrier records differ from $REGISTER ('<' is the tree, '>' the register): record a verdict the face-pair door read (OneCarrierGlue::read), or register the site with why no reading backs it"
    exit 1
  fi
  gate_ok "every reading-less one-carrier record is registered"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates"
  printf '# none\n' > "$1/$REGISTER"
}

plant() {
  mkdir -p "$1/crates/planted/src"
  printf '%b' "$2" > "$1/crates/planted/src/lib.rs"
}

plant_call() { plant "$1" 'pub fn f() { let _ = OneCarrierGlue::given_unread(true); }\n'; }
plant_turbofish() { plant "$1" 'pub fn f() { let _ = OneCarrierGlue::<f64>::given_unread(true); }\n'; }
plant_qualified() { plant "$1" 'pub fn f() { let _ = <OneCarrierGlue<f64>>::given_unread(true); }\n'; }
plant_value() { plant "$1" 'pub fn f(c: Option<bool>) { let _ = c.map(OneCarrierGlue::given_unread); }\n'; }
plant_binding() { plant "$1" 'pub fn f() { let g = OneCarrierGlue::given_unread;\n    let _ = g(true);\n}\n'; }
plant_wrapped() { plant "$1" 'pub fn f() {\n    let _ = crate::boolean::OneCarrierGlue::<f64>::\n        given_unread(\n            true,\n        );\n}\n'; }
plant_definition() { plant "$1" 'impl X {\n    pub fn given_unread(aligned: bool) -> Self { Self(aligned) }\n}\n'; }
plant_in_a_test_module() { plant "$1" '#[cfg(test)]\nmod rows { fn f() { let _ = OneCarrierGlue::given_unread(true); } }\n'; }
plant_in_a_comment() { plant "$1" '/// see [`OneCarrierGlue::given_unread`]\n// OneCarrierGlue::given_unread(true)\npub fn f() {}\n'; }
plant_a_longer_name() { plant "$1" 'pub fn f() { let _ = given_unread_twice(true); }\n'; }

plant_stale_entry() {
  printf 'crates/clean/src/lib.rs 1\n' >> "$1/$REGISTER"
}

plant_registered() {
  plant_call "$1"
  printf 'crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}

gate_selftest() {
  local want="reading-less one-carrier records differ"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_call
  gate_selftest_case "$want" plant_turbofish
  gate_selftest_case "$want" plant_qualified
  gate_selftest_case "$want" plant_value
  gate_selftest_case "$want" plant_binding
  gate_selftest_case "$want" plant_wrapped
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_passes "a registered site" plant_registered
  gate_selftest_passes "the definition alone" plant_definition
  gate_selftest_passes "a site inside a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_passes "a mention in a comment" plant_in_a_comment
  gate_selftest_passes "a longer name holding the token" plant_a_longer_name
  printf '%s selftest OK: passes a clean tree, a registered site, the definition, one in a test module, one in a comment and a longer name; fires on an unregistered call, turbofish, qualified path, function value, binding and wrapped line, and on a register entry the tree no longer carries, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
