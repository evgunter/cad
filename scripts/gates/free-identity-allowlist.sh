#!/usr/bin/env bash
# free-identity-allowlist.sh — `Decide::free_identity` is called from
# the carrier limbs' file and the contact reader's only. ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# WHY IT EXISTS. `Decide::free_identity` (C2's limb 2 at a
# parameter-family scalar; fork row 204) attaches a symbolic identity to
# a margin: at `Sym` the margin keeps its numeric channel and takes the
# identity's node, so a margin the numeric channel cannot decide is
# decided `Zero` wherever the identity's normal form is the zero form.
# That is sound only where the identity's zero form implies the
# margin's real is zero at every member of the box — limb 2's residual
# of a carrier against the surface it bounds the distance from, and the
# touch's residual of a carrier against both surfaces whose separation
# along it it reads, each formed by the limb from the same carrier and
# surfaces, and the contact reader's form against a bound of that form's
# magnitude.
# Any other caller hands the tier a claim about a margin it did not
# form, which is the capability `register_equal`'s allowlist exists to
# keep in view, reached here without `register_equal`. So the method
# stays, and the files that may call it are a list a reviewer can read.
#
# THE SITES. `crates/geom-brep/src/edge_nurbs.rs`, through the margin
# door `Margin::between_with_identity`, fed by `free_residual`:
# `limb2_enclosure_as`, whose margin is the composite's enclosure of the
# carrier's distance from the operand, and `tangent_touch_limb`, whose
# margin is the enclosure of the pair's signed separation along the
# carrier. The identity is the carrier's
# own description composed into each operand's implicit form (its frame
# made orthonormal, as the composite reads it), with the carrier's
# parameter free, several joined as a sum of squares. Zero as a form
# means the carrier lies on those surfaces at every parameter, for
# every member of the box, which is what makes the distance, or the
# separation, zero.
#
# There too, `image_is_on`, whose margin is how far an edge's image on one
# face can stand from the other face's surface, with nothing measured, and
# whose identity is that surface's implicit form along the image, its
# parameter free. Zero as a form puts the image on the surface at every
# parameter and member, so the distance is zero there; no number decides it.
# The margin is as wide as the box and the residual's own value together, so
# data that is no real number at some member has no margin and proves nothing.
#
# `crates/geom-brep/src/contact.rs` — `bound_or_identity`, its one call,
# whose margin is a bound from above of a form's magnitude over a piece
# of an edge (the dihedral's sine, its lower orders at an end, a row's
# height over a plane), at the lever it is decided at, and whose identity
# is that form at a free point.
# A form that is zero there is zero over the piece, and so is the bound.
# The sine of two analytic faces along a line or a conic is one form over
# the whole carrier (`AlongFaces::sine_numerator`) and stands for each of
# its pieces; a spline's is another on each knot span, and there each
# span's own form is asked.
#
# WHAT IT MATCHES: the method called (`m.free_identity(f)`) and the path
# named, which is how a call is spelt in UFCS (`Decide::free_identity(m,
# f)`, `<T as Decide>::free_identity(m, f)`, `T::free_identity`), the
# margin door that calls it (`between_with_identity`), and how either is
# handed on as a function value (`.map(Decide::free_identity)`).
# A definition (`fn free_identity`) names it after neither.
#
# WHAT THIS GATE DOES NOT COVER: it reads source text, so a call reached
# through a macro, a re-export under another name, or a trait object is
# invisible to it; and it says nothing about whether the site's identity
# is the right one. Adding a site is a design decision.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CALLER_SUBJECT='the carrier limbs (limb 2, the touch) and the contact reader, the only files that may CALL Decide::free_identity'
DEFINITION_SUBJECT='the files that DEFINE Decide::free_identity, where a mention is a definition and not a call'
CALLER_HOMES=(
  crates/geom-brep/src/contact.rs
  crates/geom-brep/src/edge_nurbs.rs
)
DEFINITION_HOMES=(
  crates/geom-core/src/predicate.rs
  crates/geom-core/src/sym.rs
)

gate() {
  gate_require_crate_sources
  gate_require_homes "$DEFINITION_SUBJECT" "${DEFINITION_HOMES[@]}"
  gate_require_homes "$CALLER_SUBJECT" "${CALLER_HOMES[@]}"
  local hits
  hits=$(gate_rust_code "${GATE_SOURCE_FILES[@]}" \
    | gate_grep -E '(\.|::)[[:space:]]*(free_identity|between_with_identity)([^[:alnum:]_]|$)' \
    | gate_grep -vE "$(gate_record_anchor_any "${DEFINITION_HOMES[@]}")" \
    | gate_grep -vE "$(gate_record_anchor_any "${CALLER_HOMES[@]}")" \
    | cut -c1-160)
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    gate_error "$(gate_name): a call to Decide::free_identity outside the carrier limbs and the contact reader (this file's header says why). The door attaches an identity the tier then decides a margin by; a new site is a design decision, not a call"
    exit 1
  fi
  gate_ok "Decide::free_identity is called only from the carrier limbs and the contact reader"
}

# Every exempted file is in the clean fixture, each carrying a call, so
# the clean case reds the moment one of them stops being covered; beside
# them the trait's default body and prose naming the method.
gate_plant_clean() {
  local home
  mkdir -p "$1/crates/topo/src"
  for home in "${DEFINITION_HOMES[@]}" "${CALLER_HOMES[@]}"; do
    mkdir -p "$1/${home%/*}"
    printf 'fn f<T: Decide>(a: T) -> T { a.free_identity(|_| a) }\n' > "$1/$home"
  done
  cat >> "$1/crates/geom-core/src/predicate.rs" <<'RS'
pub trait Decide {
    fn free_identity<F>(self, identity: F) -> Self {
        self
    }
}
RS
  cat > "$1/crates/topo/src/margin.rs" <<'RS'
// Never call `m.free_identity(f)` here: only its homes form both.
pub const WHY: &str = "m.free_identity(f)";
RS
}

plant_colon_after_the_home_that_is_not_a_line_number() {
  local home
  for home in "${DEFINITION_HOMES[@]}" "${CALLER_HOMES[@]}"; do
    printf 'fn f<T: Decide>(a: T) -> T { a.free_identity(|_| a) }\n' > "$1/$home:x.rs"
  done
}

plant_call_outside() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn f<T: Decide>(a: T) -> T { a.free_identity(|_| a) }\n' > "$1/crates/topo/src/margin.rs"
}

plant_ufcs_call() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn f<T: Decide>(a: T) -> T { Decide::free_identity(a, |_| a) }\n' \
    > "$1/crates/topo/src/margin.rs"
}

plant_qualified_ufcs_call() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn f<T: Decide>(a: T) -> T { <T as Decide>::free_identity(a, |_| a) }\n' \
    > "$1/crates/topo/src/margin.rs"
}

plant_margin_door() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn f<T: Decide>() { Margin::<T>::between_with_identity(0.0, 1.0, |_| T::zero()); }\n' \
    > "$1/crates/topo/src/margin.rs"
}

plant_path_as_a_value() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn f<T: Decide>(a: Option<T>) -> Option<T> { a.map(|m| T::free_identity(m, |_| m)) }\n' \
    > "$1/crates/topo/src/margin.rs"
}

plant_call_after_block_comment() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn f<T: Decide>(a: T) -> T { /* why */ a.free_identity(|_| a) }\n' \
    > "$1/crates/topo/src/margin.rs"
}

# Another file inside geom-brep: the allowlist is per FILE.
plant_call_in_another_geom_brep_file() {
  mkdir -p "$1/crates/geom-brep/src"
  printf 'fn f<T: Decide>(a: T) -> T { a.free_identity(|_| a) }\n' \
    > "$1/crates/geom-brep/src/certify.rs"
}

gate_selftest() {
  local want="a call to Decide::free_identity outside the carrier limbs and the contact reader"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_call_outside
  gate_selftest_case "$want" plant_call_after_block_comment
  gate_selftest_case "$want" plant_ufcs_call
  gate_selftest_case "$want" plant_qualified_ufcs_call
  gate_selftest_case "$want" plant_margin_door
  gate_selftest_case "$want" plant_path_as_a_value
  gate_selftest_case "$want" plant_call_in_another_geom_brep_file
  gate_selftest_case "$want" plant_colon_after_the_home_that_is_not_a_line_number
  gate_selftest_passes "the trait default, the definitions, the callers and prose" gate_plant_clean
  gate_selftest_homes \
    --subject "$DEFINITION_SUBJECT" "${DEFINITION_HOMES[@]}" \
    --subject "$CALLER_SUBJECT" "${CALLER_HOMES[@]}"
  printf '%s selftest OK: passes a clean fixture carrying every definition and caller file it exempts, the trait default and prose that names the method; fires on a call from another crate, on one spelt in UFCS (bare, qualified `<T as Decide>::`, and through the scalar `T::`), on the margin door that calls it, on one hidden behind a block comment, on a second file inside geom-brep, and at the colon-carrying path a home skip that ends at `:` exempts; and it stays RED, with a diagnosis, when `grep` itself cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
