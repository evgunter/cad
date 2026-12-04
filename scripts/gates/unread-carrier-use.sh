#!/usr/bin/env bash
# unread-carrier-use.sh — counts the production sites where a
# one-carrier act stands on no reading: the reading-less mint of a use,
# `topo::boolean::CarrierUse::restated_unread`, and a one-record token's
# reading restated with none behind it, `one_record::Reading::Unread`.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE it serves (`docs/DESIGN.md` `[coincidence.door]`: "a verdict
# decided from values moves only the faces it was read over"): what acts
# on two faces as one carrier takes a use of a verdict the face-pair door
# read over them, checked by keys (`SameCarrier::used_on`). Two acts
# have no such verdict yet and restate one with no reading behind it: a
# pair an n-ary fold step is given (`OneCarrierGlue::Given`, through
# `restated_unread`) and a coplanar merge's run (`Body::run_token`,
# through `Reading::Unread`). Each site is counted
# per file at THE PINS (`unread-carrier-use.counts`): a new site reds
# until it is registered with why no reading backs it, and a count that
# falls reds until it is lowered.
#
# WHAT THE MATCHER CANNOT SEE: a call through a `use` that renames the
# function or its type, or through a function pointer taken of it; a
# call in a `#[cfg(test)]` module, which is no production site. The
# matcher reads `CarrierUse::restated_unread(`, `Self::restated_unread(`
# and `Reading::Unread(` on the code view, comments and strings
# stripped; a `Reading::Unread` matched by a pattern is counted too.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/unread-carrier-use.counts
SITE_RE='((CarrierUse|Self)::restated_unread|(^|[^[:alnum:]_])Reading::Unread)[[:space:]]*\('

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the reading-less use register"
  gate_production_sources
  local view
  view=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}")
  local live want
  live=$(printf '%s\n' "$view" | gate_grep -E "$SITE_RE" | gate_record_file | sort | uniq -c \
    | awk '{ print $2, $1 }')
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

plant_unregistered() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f() { let _ = CarrierUse::restated_unread(true, a, b); }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_wrapped() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f() {\n    let _ = crate::boolean::CarrierUse::restated_unread(\n        true,\n        a,\n        b,\n    );\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_stale_entry() {
  printf 'crates/clean/src/lib.rs 1\n' >> "$1/$REGISTER"
}

plant_registered() {
  plant_unregistered "$1"
  printf 'crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows { fn f() { let _ = CarrierUse::restated_unread(true, a, b); } }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_unread_reading() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f() { let _ = Reading::Unread(ReadOn { faces, records }); }\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_comment() {
  mkdir -p "$1/crates/planted/src"
  printf '/// see [`CarrierUse::restated_unread`]\n// CarrierUse::restated_unread(true, a, b)\npub fn f() {}\n' \
    > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="reading-less one-carrier uses differ"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_unregistered
  gate_selftest_case "$want" plant_wrapped
  gate_selftest_case "$want" plant_unread_reading
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_passes "a registered site" plant_registered
  gate_selftest_passes "a site inside a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_passes "a mention in a comment" plant_in_a_comment
  printf '%s selftest OK: passes a clean tree, a registered site, one in a test module and one in a comment; fires on an unregistered site (one line, wrapped, or an unread token reading) and on a register entry the tree no longer carries, and stays RED when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
