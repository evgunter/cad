#!/usr/bin/env bash
# bit-identity-consumer.sh — the bit-identity consumer tripwire
# (retirement landed, M4 PR 5). ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# Bit-identity coincidence checking is RETIRED from production
# (M4 PR 5; DESIGN.md roadmap; Ev, #53): a coincidence is its
# margin's to decide (D10), and no row reads a coincidence between two
# cells. The rows are scalar plumbing, or the one decision DESIGN
# [extensibility] (#7287) makes on stored values, a collapsed side:
#  - bit_identity.rs — the sanctioned seam itself;
#  - interval.rs — Interval::repr_bits over its OWN storage:
#    scalar plumbing (exact-representation access), never a
#    coincidence comparison; and Interval::same_enclosure, repr_bits
#    equality of two stored enclosures, which is a comparison and so
#    is part of the channel this gate watches (its callers are
#    scanned like any other use);
#  - spline/blossom.rs — same_enclosure in split_restrict's de
#    Casteljau step: equal neighbours (same bounds AND decoration)
#    step to themselves. It picks between two sound enclosures of the
#    same value and decides nothing, so it is not a coincidence
#    decision (D10's clause governs whether cells coincide; reviewed
#    on #5123);
#  - geom-brep certify.rs — certify_side_row's same_span: eq_bits of
#    a chart-image certificate's interval against the one asked of it.
#    It picks the certificate over certifying again, two sound paths,
#    and decides nothing: a false "no" costs the certify (#6728);
#  - eval/memo.rs — HASHES exact bits into content keys (spec D4
#    "values AS BITS"): scalar plumbing, never a comparison;
#  - geom-brep chart_singularity.rs — one_stored_point: a spline
#    net's singular set is a boundary iso whose control points are all
#    one STORED point, read on the stored values with no band (DESIGN
#    [extensibility], ratified on #7287). It reads which description
#    the net holds, and decides no coincidence between two cells;
#  - geom surfaces/nurbs.rs — Column::through keeps a blend of one
#    stored point with itself as that point, so the knot algebra
#    keeps a collapsed side one stored point (the same clause): it
#    picks between two sound values of one blend, whose tangent a dual
#    keeps, and decides nothing;
#  - sweep skin.rs — one_stored_row: a skin's lane whose sections all
#    hold one stored point (a loft's pinned corner) passes through as
#    that point (its value: a dual keeps the solve's tangent), so the
#    wall's side is collapsed (the same clause). It reads which
#    description the sections hold, and decides nothing.
# The wrappers one_stored_point and one_stored_row are the channel
# under another name, as same_enclosure is, so their callers are
# scanned like any other use.
# The tripwire stays ARMED: any NEW file using the channel fails
# here — a new production consumer is a design regression against
# the ratified retirement (add nothing without a DESIGN.md
# revision). Docs may name the channel; code may not use it
# unlisted, so the scan reads `lib.sh`'s code-only view: comments
# and string literals are gone in BOTH directions, where the
# leading-`//` filter this gate carried stripped neither a trailing
# comment nor a block one.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# THE NON-CONSUMER ROWS, as paths and held once: the filter's exemption,
# `gate_require_homes`'s subject check and the clean fixture all read
# this list, and what that buys is argued at that check.
NON_CONSUMER_SUBJECT='the non-consumer rows, which reach the bit channel as scalar plumbing rather than as a coincidence comparison'
NON_CONSUMER_HOMES=(
  crates/geom-core/src/bit_identity.rs
  crates/geom-core/src/interval.rs
  crates/editor-core/src/eval/memo.rs
  crates/geom-core/src/spline/blossom.rs
  crates/geom-brep/src/certify.rs
  crates/geom-brep/src/chart_singularity.rs
  crates/geom/src/surfaces/nurbs.rs
  crates/sweep/src/skin.rs
)

gate() {
  gate_require_crate_sources
  gate_require_homes "$NON_CONSUMER_SUBJECT" "${NON_CONSUMER_HOMES[@]}"
  local hits
  hits=$(gate_rust_code "${GATE_SOURCE_FILES[@]}" \
    | gate_grep -E 'bit_identity::|repr_bits|eq_bits|same_enclosure|one_stored_(row|point)' \
    | gate_grep -vE "$(gate_record_anchor_any "${NON_CONSUMER_HOMES[@]}")")
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    gate_error "bit-identity channel use above — the channel is RETIRED from production (M4 PR 5); decide a coincidence by its margin (D10), or revise DESIGN.md before adding any consumer"
    exit 1
  fi
  gate_ok "no bit-identity consumer outside the ${#NON_CONSUMER_HOMES[@]} non-consumer rows"
}

# EVERY ROW IS IN THE CLEAN FIXTURE, which is `lib.sh`'s
# exact-skip contract read for a whole-file skip: a skip no fixture
# exercises is dead in every case, and an anchor that over-narrows is
# then noticed by nobody. Each home carries the channel use it is
# exempted FOR, so the clean case reds the moment one of them stops
# being covered.
gate_plant_clean() {
  gate_plant_clean_sources "$1"
  local home
  for home in "${NON_CONSUMER_HOMES[@]}"; do
    mkdir -p "$1/${home%/*}"
    printf 'pub fn same(a: f64, b: f64) -> bool { geom_core::bit_identity::eq_bits(a, b) }\n' \
      > "$1/$home"
  done
}

# The home followed by a colon that is not a line number — one of the
# three shapes `gate_record_anchor`'s header enumerates, and the one a
# skip that ends at `:` exempts.
plant_colon_after_the_home_that_is_not_a_line_number() {
  local home
  for home in "${NON_CONSUMER_HOMES[@]}"; do
    printf 'pub fn same(a: f64, b: f64) -> bool { geom_core::bit_identity::eq_bits(a, b) }\n' \
      > "$1/$home:x.rs"
  done
}

plant() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn same(a: f64, b: f64) -> bool { geom_core::bit_identity::eq_bits(a, b) }\n' \
    > "$1/crates/planted/src/lib.rs"
}

# A caller of the stored-enclosure comparison: `same_enclosure` wraps
# `repr_bits` inside interval.rs's exempt home, so a gate that matched
# only the inner names could not see who compares.
plant_same_enclosure() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn same(a: Interval, b: Interval) -> bool { a.same_enclosure(b) }\n' \
    > "$1/crates/planted/src/lib.rs"
}

# A caller of the stored-point wrappers: `one_stored_row` wraps
# `bit_identity::one_stored_point` inside chart_singularity.rs's exempt
# home, so a gate that matched only the inner names could not see it.
plant_one_stored_row() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn same(r: &[P]) -> bool { geom_brep::chart_singularity::one_stored_row(r) }\n' \
    > "$1/crates/planted/src/lib.rs"
}

# A use hidden behind a block comment on one line: the leading-`//`
# filter read the whole line as code and the matcher fired on the prose
# beside it. Both halves of that are wrong and this case pins the fix.
plant_after_block_comment() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn same(a: f64, b: f64) -> bool { /* why */ geom_core::bit_identity::eq_bits(a, b) }\n' \
    > "$1/crates/planted/src/lib.rs"
}

# THE NEAR MISSES: prose naming the retired channel is exactly what the
# docs are supposed to do, and a gate that reds on it is the cry-wolf
# half that pushes the next reader toward an allowlist entry.
plant_prose_only() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '//! The bit channel (bit_identity::eq_bits) is retired.\n'
    printf '/// Do not call repr_bits here.\n'
    printf '/*\n * eq_bits is named in this block comment only.\n */\n'
    printf 'pub const WHY: &str = "bit_identity::eq_bits";\n'
    printf 'pub fn ok(a: f64) -> f64 { a } // and repr_bits in a trailing one\n'
  } > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="bit-identity channel use above"
  gate_selftest_clean
  # A `grep` that cannot run is the failure this gate cannot see for
  # itself: it produces no hits, and no hits is what a clean tree
  # produces. Proved here rather than asserted, because before
  # `gate_grep` this exact fixture printed OK and exited 0.
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant
  gate_selftest_case "$want" plant_after_block_comment
  gate_selftest_case "$want" plant_same_enclosure
  gate_selftest_case "$want" plant_one_stored_row
  gate_selftest_case "$want" plant_colon_after_the_home_that_is_not_a_line_number
  gate_selftest_passes "prose, doc comments and a string literal naming the channel" plant_prose_only
  gate_selftest_homes --subject "$NON_CONSUMER_SUBJECT" "${NON_CONSUMER_HOMES[@]}"
  printf '%s selftest OK: passes a clean fixture carrying every non-consumer row, and prose/doc/string mentions of the channel; fires on a use, on a `same_enclosure` caller, on a `one_stored_row` caller, on a use hidden behind a block comment, and at the colon-carrying path a home skip that ends at `:` exempts; and it stays RED, with a diagnosis, when `grep` itself cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
