#!/usr/bin/env bash
# unread-carrier-use.sh — counts the production call sites of the one
# mint of a one-carrier use no verdict was read for,
# `OneCarrierGlue::unread_use_on`
# (`crates/topo/src/boolean/carrier_pair/verdict.rs`). ONE home; ci.yml's
# `lint` job runs every gate in this directory.
#
# THE RULE it serves (`docs/DESIGN.md` `[coincidence.door]`: "a verdict
# decided from values moves only the faces it was read over"): what acts
# on two faces as one carrier takes a use of a verdict the face-pair door
# read over them, checked by keys (`SameCarrier::used_on`). A pair an
# n-ary fold step is given has no such verdict in the step; the glue
# records its orientation alone (`OneCarrierGlue::given`), and a use of it
# restates that orientation on whatever faces it is asked for.
#
# WHAT THE TYPE FENCES, AND WHAT IS LEFT TO THIS GATE. A `CarrierUse`'s
# fields and `OneCarrierGlue`'s variants are private to `verdict.rs`, and
# the glue hands out no use itself: a read glue yields its verdict, whose
# key check is the read mint, and `unread_use_on` is the only function
# outside `verdict.rs` that turns a given glue into a use. So every
# reading-less use is minted at a call of that one name, and this gate
# counts the calls: every mention in production code but the definition,
# per file, at THE PINS (`unread-carrier-use.counts`). A new site reds
# until it is registered with why no reading backs it; a count that falls
# reds until lowered. ITS BLIND SPOT: nothing fences `verdict.rs` from
# itself; a second mint written inside it (a `From<bool>`, another
# constructor of `CarrierUse`) is counted nowhere.
#
# WHAT THE MATCHER SEES: the token `unread_use_on` on the code view
# (comments and strings stripped), in any spelling that names it: a
# method call, a chain through the glue's door
# (`GluedPair::one_carrier_glue()?.unread_use_on(..)`), a turbofish, a
# qualified path, the function as a value, a binding of it, a line
# wrapped anywhere around it. An associated function cannot be imported,
# so no `use` renames it. WHAT IT CANNOT SEE: a second use of a function
# value bound once (the binding is counted, its calls are not); a call in
# a `#[cfg(test)]` item, which is no production site.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/unread-carrier-use.counts
SITE_RE='(^|[^[:alnum:]_])unread_use_on([^[:alnum:]_]|$)'
DEFINITION_RE='fn[[:space:]]+unread_use_on([^[:alnum:]_]|$)'

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the reading-less one-carrier use register"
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
    gate_error "reading-less one-carrier uses differ from $REGISTER ('<' is the tree, '>' the register): use a verdict the face-pair door read (SameCarrier::used_on), or register the site with why no reading backs it"
    exit 1
  fi
  gate_ok "every reading-less one-carrier use is registered"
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

plant_call() { plant "$1" 'pub fn f(g: &OneCarrierGlue<f64>) { let _ = g.unread_use_on((a, x), (b, y)); }\n'; }
plant_through_the_door() { plant "$1" 'pub fn f() -> Option<CarrierUse> {\n    GluedPair::<f64>::given_as(x, y, GivenDecision::Rest).one_carrier_glue()?.unread_use_on((a, x), (b, y))\n}\n'; }
plant_turbofish() { plant "$1" 'pub fn f() { let _ = OneCarrierGlue::<f64>::unread_use_on(&g, (a, x), (b, y)); }\n'; }
plant_qualified() { plant "$1" 'pub fn f() { let _ = <OneCarrierGlue<f64>>::unread_use_on(&g, (a, x), (b, y)); }\n'; }
plant_value() { plant "$1" 'pub fn f(c: Vec<G>) { let _ = c.iter().map(OneCarrierGlue::unread_use_on); }\n'; }
plant_binding() { plant "$1" 'pub fn f() { let m = OneCarrierGlue::unread_use_on;\n    let _ = m(&g, (a, x), (b, y));\n}\n'; }
plant_wrapped() { plant "$1" 'pub fn f() {\n    let _ = glue\n        .\n        unread_use_on(\n            (a, x), (b, y),\n        );\n}\n'; }
plant_definition() { plant "$1" 'impl X {\n    pub fn unread_use_on(&self, a: A, b: B) -> Option<U> { None }\n}\n'; }
plant_in_a_test_module() { plant "$1" '#[cfg(test)]\nmod rows { fn f() { let _ = g.unread_use_on((a, x), (b, y)); } }\n'; }
plant_in_a_comment() { plant "$1" '/// see [`OneCarrierGlue::unread_use_on`]\n// g.unread_use_on((a, x), (b, y))\npub fn f() {}\n'; }
plant_a_longer_name() { plant "$1" 'pub fn f() { let _ = g.unread_use_on_twice(true); }\n'; }

plant_stale_entry() {
  printf 'crates/clean/src/lib.rs 1\n' >> "$1/$REGISTER"
}

plant_registered() {
  plant_call "$1"
  printf 'crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}

gate_selftest() {
  local want="reading-less one-carrier uses differ"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_call
  gate_selftest_case "$want" plant_through_the_door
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
  printf '%s selftest OK: passes a clean tree, a registered site, the definition, one in a test module, one in a comment and a longer name; fires on an unregistered call, one through the glue door, turbofish, qualified path, function value, binding and wrapped line, and on a register entry the tree no longer carries, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
