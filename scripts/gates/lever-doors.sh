#!/usr/bin/env bash
# lever-doors.sh — a ratchet on the lever doors that take a caller's
# number or point. ONE home; ci.yml's `lint` job runs every gate in this
# directory.
#
# THE RULE it serves (`crates/geom-core/README.md`, "Levers and extents"): a
# verdict's lever arm is built only from its sources, and the consumed
# extent it is read off "never from a length a caller vouches for".
#
# WHAT THIS GATE HOLDS, and it is less than the rule: the named doors
# below are referenced by name only in their homes, and elsewhere at a
# count per file and door that only falls. So a new reference to a named
# door is red, and so is one door's site swapped for another's in a
# file. It does not hold that no length a caller vouches for becomes a
# lever: see WHAT IT DOES NOT HOLD.
#
# THE DOORS (`lever_doors.py`'s `DOORS`, each with its home):
#
#  - the bare curvature arms, `Lever::curvature_radius` and
#    `Lever::within_curvature`: home, geom-brep's `curvature_arm.rs`,
#    whose readers take the carrier;
#  - the arm of a sine over two faces that bend, `Lever::within_bend`:
#    home, geom-brep's `parting.rs`;
#  - an extent of the caller's own points: `ExtentBall::point`,
#    `ExtentBall::of_box`, `ExtentBall::box_diagonal`,
#    `points_lever_from`, `points_diameter`;
#  - an extent widened, scaled or measured by the caller's number:
#    `ExtentBall::of_cover_within`, `lever_from_point_and_plane` (its
#    normal is the caller's, unit or not), `Reach::of_face`, a
#    `Reach::Measured` or `Reach::Face` literal, geom-brep's
#    crate-private `of_crossing_cylinders` (two axis lines and two
#    radii) and `generator_lever` (an axis line and a slope),
#    and the extent home's own `hinge_lever` and `turn_lever`: home,
#    geom-brep's `extent.rs`.
#
# `Lever`'s own field is private to its module, so no gate holds it.
# `lever-sources.sh` holds the doors that name no source at all
# (`of_consumed_extent`, `unsourced`, the fixtures).
#
# THE COUNTS ONLY FALL, against the base's (GATE_BASE): the same
# counter runs on the base's tree (lib.sh's `gate_base_tree`) and
# `census_ratchet.py` reds any (door, file) that rose. There
# is no table: a change that clears a site does nothing else. A file git
# moved keeps its base count; a file split from another names it in a
# `// census-origin: OLD_PATH` comment, and its count is summed with the
# origin's and held to the origin's base count.
#
# WHAT IT COUNTS: every reference in production code (comments, string
# literals and `#[cfg(test)]` items stripped, test-only mounts dropped,
# read a statement at a time so a call split over lines is one text)
# under every crate's src, and under demos/ and benches/. A turbofish on
# one of the three types and a qualified path to one are read as the
# type. A test may hand a door its stated scale.
#
# WHAT IT DOES NOT HOLD, which review and the residue row
# (`work/lever/lever-doors-pinned-sites-await-a-geometry-read.md`)
# carry:
#  - a WRAPPER: a `pub fn` in a counted file that takes a number or a
#    point and hands it to its counted site is callable from any file,
#    uncounted (the row lists the ones that exist);
#  - geometry built by hand: `Surface`, `Frame` and `Curve3` have
#    public fields, a conic and `geom::cover::Cover` public
#    constructors, and geom-brep's `PlaneCylinder` pose (which
#    `Reach::ruled_pivot_lever` reads) crate-public ones, so a caller's
#    length reaches every reading constructor through a carrier, a
#    span, a cover or a pose it made;
#  - a caller's point: `lever_from(p)` and `lever_from_either(p, q)`
#    read from any pivot, the curvature home's
#    `curvature_lever_arm(cone, p)` and `parallel_curvature_arm(s, p)`
#    read `p`'s distance from an axis, and its
#    `chart_curvature_arm(lane, chart, p, reach)` reads a chart at any
#    point;
#  - a door called through a macro's expansion, or as `Self::door(…)`
#    in a trait impl for `geom_brep::Reach` in another crate (impls of
#    `Lever` and `ExtentBall`, and renames or aliases of the three
#    types and of the held free fns, are red);
#  - generics nested three deep in a turbofish or a qualified path to
#    one of the three types (the normalisation reads two levels);
#  - a variant door reached by import inside geom-brep
#    (`use crate::Reach::*;`, then a bare `Measured { .. }` or
#    `Face { .. }`);
#  - a lever's length read back (`Lever::length`) and multiplied by
#    hand outside `Margin::levered`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
CENSUS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lever_doors.py"

RULE="read the lever off the carrier it comes from (geom_brep::curvature_arm's readers, ExtentBall::of_cover of the consumed entity's cover, Reach::of_span), not off a number or a point the call site computed"
BASE_SPECS=('crates/*/src/**' 'demos/**' 'benches/**')

# The counter over the tree at the working directory (lib.sh, "THE
# BASE'S CENSUS").
census_of_tree() {
  gate_require_crate_sources
  gate_production_sources
  local extra
  mapfile -t extra < <(find demos benches -type f -name '*.rs' -not -path '*/target/*' \
    -not -path '*/tests/*' 2>/dev/null | sort)
  CENSUS_FILES=("${GATE_PRODUCTION_FILES[@]}" ${extra[@]+"${extra[@]}"})
  GATE_SCAN_FILES=${#CENSUS_FILES[@]}
  gate_rust_code --skip-cfg-test --statements "${CENSUS_FILES[@]}" | python3 "$CENSUS" "$@"
}

gate() {
  local report now=$GATE_VIEW_FILE.census-now raised=$GATE_VIEW_FILE.raised
  local base_note="no base given (GATE_BASE unset), so no count was compared with one"
  local based=false
  gate_base_census_start "${BASE_SPECS[@]}" && based=true
  if ! census_of_tree ${LINES_FOR:+--lines "$LINES_FOR"} > "$now"; then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  report=$(cat "$now")
  if ! grep -q '^TOTAL [0-9]' <<<"$report"; then
    gate_error "$(gate_name): the counter exited without its TOTAL line — it did not finish its census, which is not a pass"
    exit 1
  fi
  : > "$raised"
  if [ "$based" = true ]; then
    gate_base_census_compare "$now" "$raised" crates demos benches
    base_note="none above $GATE_BASE_READ"
  fi
  grep '^SITE ' <<<"$report" || true
  local failed=0
  if [ -s "$raised" ]; then
    cat "$raised"
    gate_error "a lever door that takes a caller's number or point is referenced more often than before this change (above; LINES_FOR=FILE lists a file's counted sites). A file moved by git keeps its base count; a file split from another names it (\`// census-origin: OLD_PATH\`), and its count is summed with the origin's. Otherwise — $RULE"
    failed=1
  fi
  if grep -q '^ALIAS ' <<<"$report"; then
    grep '^ALIAS ' <<<"$report"
    gate_error "Lever, ExtentBall, Reach or a held free fn is renamed or aliased (above), which takes a door's references out of this count: spell it by its own name"
    failed=1
  fi
  if grep -q '^IMPL ' <<<"$report"; then
    grep '^IMPL ' <<<"$report"
    gate_error "an impl of Lever, ExtentBall or Reach outside its home (above), where \`Self::door(…)\` is out of this count's sight: the type's constructors live in its home"
    failed=1
  fi
  [ "$failed" -eq 0 ] || exit 1
  gate_ok "the named lever doors that take a caller's number or point are referenced only in their homes and at no more sites than the base ($(sed -n 's/^TOTAL //p' <<<"$report") counted sites; $base_note)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom-brep/src" "$1/crates/geom-core/src"
  printf 'pub fn circle_curvature_arm(c: &Circle) -> Lever<f64> { Lever::curvature_radius(c.radius) }\n' \
    > "$1/crates/geom-brep/src/curvature_arm.rs"
  {
    printf 'impl<T> ExtentBall<T> {\n    pub fn point(p: P) -> Self { Self::new(p, 0.0) }\n}\n'
    printf 'pub fn points_diameter(p: &[P]) -> Lever<f64> { Lever::of_consumed_extent(far(p)) }\n'
  } > "$1/crates/geom-brep/src/extent.rs"
  {
    printf 'pub struct Lever<T>(T);\n'
    printf 'impl<T> Lever<T> {\n    pub fn curvature_radius(r: T) -> Self { Self(r) }\n}\n'
  } > "$1/crates/geom-core/src/predicate.rs"
}

POINT_SITE='pub fn v(p: P, q: P) -> Lever<f64> { geom_brep::ExtentBall::point(q).lever_from(p) }\n'

# The fixture as a repository whose one commit is the base GATE_BASE=HEAD
# names; a case planted after it is the change.
commit_base() {
  git -C "$1" init -q
  git -C "$1" add -A
  git -C "$1" -c user.name=gate -c user.email=gate@localhost commit -qm base
}
# based PLANTER DIR — PLANTER's site is new since the base.
based() { commit_base "$2"; "$1" "$2"; }

plant_point_site() {
  # shellcheck disable=SC2059
  printf "$POINT_SITE" >> "$1/crates/clean/src/lib.rs"
}

plant_in_a_test() {
  printf '#[cfg(test)]\nmod tests {\n    fn t() { let _ = Lever::curvature_radius(1.0); }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_alias_of_a_holder() {
  printf 'type Unmated<T> = Vec<(K, geom_core::Lever<T>)>;\n' >> "$1/crates/clean/src/lib.rs"
}

plant_bare_radius() {
  printf 'pub fn v(len: f64) -> Lever<f64> { Lever::curvature_radius(len) }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_turbofish_over_lines() {
  printf 'pub fn v(q: P) -> B {\n    geom_brep::ExtentBall::<\n        f64,\n    >::point(q)\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_qualified_path() {
  printf 'pub fn v(p: P, q: P) -> Lever<f64> { <geom_brep::ExtentBall<f64>>::point(q).lever_from(p) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_scaled_normal() {
  printf 'pub fn v(c: &C, p: P, n: V) -> Lever<f64> { ExtentBall::of_cover(c).lever_from_point_and_plane(p, (p, n)) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_measured_literal() {
  mkdir -p "$1/crates/geom-brep/src"
  printf 'pub fn v(p: P, len: f64) -> Reach<f64> { Reach::Measured { at: p, lever: len } }\n' \
    > "$1/crates/geom-brep/src/other.rs"
}

plant_curvature_in_the_extent_home() {
  printf 'pub fn w(len: f64) -> Lever<f64> { Lever::session_box().within_curvature(1.0 / len) }\n' \
    >> "$1/crates/geom-brep/src/extent.rs"
}

plant_fn_pointer() {
  printf 'pub fn v(ps: &[P]) -> Vec<B> { ps.iter().copied().map(geom_brep::ExtentBall::point).collect() }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

# One door's site swapped for another door's: the file's total is
# unmoved, and two counts are.
plant_swapped_door() {
  plant_point_site "$1"
  commit_base "$1"
  sed -i 's/geom_brep::ExtentBall::point(q).lever_from(p)/Lever::curvature_radius(1.0)/' "$1/crates/clean/src/lib.rs"
}

plant_alias() {
  printf 'use geom_brep::ExtentBall as Ball;\npub fn v(q: P) -> Ball { Ball::point(q) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_renamed_free_fn() {
  printf 'use geom_brep::points_diameter as pd;\npub fn v(a: &[P]) -> Lever<f64> { pd(a) }\npub fn w(a: &[P]) -> Lever<f64> { pd(a) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_impl_outside_home() {
  printf 'impl<T> ExtentBall<T> {\n    pub fn sneak(q: P) -> Self { Self::point(q) }\n}\n' \
    > "$1/crates/geom-brep/src/other.rs"
}

# A site in `held.rs` at the base.
plant_base() {
  mkdir -p "$1/crates/held/src"
  # shellcheck disable=SC2059
  printf "$POINT_SITE" > "$1/crates/held/src/held.rs"
  commit_base "$1"
}

plant_raised() {
  plant_base "$1"
  # shellcheck disable=SC2059
  printf "$POINT_SITE" | sed 's/fn v/fn w/' >> "$1/crates/held/src/held.rs"
}

# A site gone: the count falls, and no table is edited.
plant_fallen() {
  plant_base "$1"
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/held/src/held.rs"
}

plant_moved() {
  plant_base "$1"
  git -C "$1" mv crates/held/src/held.rs crates/held/src/new.rs
}

# A site moved out of `held.rs` into a new file that names it.
plant_split_named() {
  plant_base "$1"
  { printf '// census-origin: crates/held/src/held.rs\n'; cat "$1/crates/held/src/held.rs"; } > "$1/crates/held/src/half.rs"
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/held/src/held.rs"
  git -C "$1" add -A
}

# The same move with no origin named: a new file's site is a rise.
plant_split_unnamed() {
  plant_base "$1"
  cp "$1/crates/held/src/held.rs" "$1/crates/held/src/half.rs"
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/held/src/held.rs"
  git -C "$1" add -A
}

# A NEW site in a new file naming an origin whose own count is unmoved.
plant_new_site_naming() {
  plant_base "$1"
  { printf '// census-origin: crates/held/src/held.rs\n'; printf "$POINT_SITE"; } > "$1/crates/held/src/extra.rs"
}

plant_repo_without_base() { git -C "$1" init -q; }

# Each word a statement is read for, alone in one: a door spelled with no
# type is counted, and a type renamed is an alias. Straight through the
# counter, which passes over a statement at a time.
UNTYPED_DOORS=(curvature_radius within_curvature within_bend points_lever_from points_diameter of_cover_within
  lever_from_point_and_plane of_crossing_cylinders generator_lever hinge_lever turn_lever)
words_alone() {
  local word n=0 records='' out
  for word in "${UNTYPED_DOORS[@]}"; do n=$((n + 1)); records+="crates/p/src/lib.rs:$n:x.$word(p)"$'\n'; done
  for word in Lever ExtentBall Reach; do n=$((n + 1)); records+="crates/p/src/lib.rs:$n:use g::$word as Q"$'\n'; done
  out=$(printf '%s' "$records" | python3 "$CENSUS")
  for word in "${UNTYPED_DOORS[@]}"; do
    grep -qx "COUNT $word 1 crates/p/src/lib.rs" <<<"$out" \
      || { printf 'SELFTEST FAILED: the counter does not count `%s` alone in a statement:\n%s\n' "$word" "$out" >&2; exit 1; }
  done
  [ "$(grep -c '^ALIAS ' <<<"$out")" = 3 ] \
    || { printf 'SELFTEST FAILED: the counter does not see an alias of each of the three types:\n%s\n' "$out" >&2; exit 1; }
}

gate_selftest() {
  unset GATE_BASE
  words_alone
  gate_selftest_clean
  gate_selftest_without_tool python3 "the counter failed"
  gate_selftest_passes "a new site with no base to compare (GATE_BASE unset)" plant_point_site
  export GATE_BASE=HEAD
  gate_selftest_passes "the fixture against itself as the base" commit_base
  gate_selftest_passes "a bare radius in a test" based plant_in_a_test
  gate_selftest_passes "a type alias that only holds a Lever" based plant_alias_of_a_holder
  local c
  for c in plant_point_site plant_bare_radius plant_turbofish_over_lines plant_qualified_path \
      plant_scaled_normal plant_measured_literal plant_curvature_in_the_extent_home plant_fn_pointer; do
    gate_selftest_case "more often than before this change" based "$c"
  done
  gate_selftest_case --also "RAISED curvature_radius crates/clean/src/lib.rs: 0 -> 1" "more often than before this change" plant_swapped_door
  gate_selftest_case "renamed or aliased" based plant_alias
  gate_selftest_case "renamed or aliased" based plant_renamed_free_fn
  gate_selftest_case "outside its home" based plant_impl_outside_home
  gate_selftest_case --also "RAISED ExtentBall::point crates/held/src/held.rs: 1 -> 2" "more often than before this change" plant_raised
  gate_selftest_passes "a site gone, with nothing else edited" plant_fallen
  gate_selftest_passes "a file git moved, its base count under the new path" plant_moved
  gate_selftest_passes "a split file that names its origin" plant_split_named
  gate_selftest_case "more often than before this change" plant_split_unnamed
  gate_selftest_case "more often than before this change" plant_new_site_naming
  gate_selftest_main_merge plant_point_site "more often than before this change" \
    "RAISED ExtentBall::point crates/clean/src/lib.rs: 1 -> 3" "RAISED ExtentBall::point crates/clean/src/lib.rs: 3 -> 4"
  gate_selftest_case "is not a commit" plant_repo_without_base
  unset GATE_BASE
  printf '%s selftest OK: passes a clean fixture, a new site with no base, the fixture against itself, a door in a test, a type alias that only holds a Lever, a site gone with no other edit, a file git moved and a split file naming its origin; fires against the base on a point extent, a bare radius, a turbofish split over lines, a qualified path, a caller'"'"'s plane normal, a Measured literal, a curvature arm in the extent home, a fn pointer, one door swapped for another in a file, a raised count, a split half naming no origin and a new site naming an unchanged origin; fires on an alias of a type and of a free fn and an impl outside the home; counts each door spelled with no type, and sees an alias of each type, alone in its statement; refuses a base that is not a commit; diagnoses a counter that cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
