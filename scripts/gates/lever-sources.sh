#!/usr/bin/env bash
# lever-sources.sh — a verdict's lever arm names its source. ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`crates/geom-core/README.md`, "Levers and extents", ratified on
# PR 6329): `Margin::levered` takes a `geom_core::Lever`, built from a
# read of the consumed extent (`geom_brep::Reach` and its ball payload
# `ExtentBall`), a curvature arm, or the session box.
#
# WHAT THIS GATE HOLDS. The type has no constructor that takes a bare
# length without naming a source. Three doors do take one, and this
# gate holds two of them:
#
#  - `Lever::of_consumed_extent`, the extent's own door, is referenced
#    only in the extent's home (geom-brep's `extent.rs`, the whole file)
#    and at the items EXTENT_ITEMS names below it: its definition in
#    geom-core's `predicate.rs`, and the spiric's torus ball in geom's
#    `curves.rs` (`geom` sits below `geom_brep`, so `ExtentBall::of_cover`
#    is out of reach there, and the curve it reads is not built yet),
#    each pinned to its count.
#  - `unsourced` (`Lever::unsourced`, `ExtentBall::unsourced`): an arm
#    that fits no source. Ev ruled these doors are to be deleted, so the
#    sites are a debt list (`scripts/gates/README.md`, "What a census
#    compares the tree against"): the same counter runs on the merge
#    base's tree (GATE_BASE, lib.sh's `gate_base_census_start`) and
#    `census_ratchet.py` reds a file whose count rose above the base's.
#    A fall edits nothing; a file git moved keeps its base count, and a
#    file split from another names it (`// census-origin: OLD_PATH`).
#    Every site carries a `// Unsourced lever: …` line on its call or
#    above it in the same statement, saying what the arm is and why it
#    fits no source.
#
# The third, the fixture doors (`test_support::fixture_lever`,
# `Reach::fixture`, `ExtentBall::fixture`), is a test's length or ball
# with no geometry behind it. The compiler holds it: each is declared
# under `cfg(any(test, feature = "test-support"))`, and
# `test-features-dev-only.sh` keeps that feature off every non-dev edge,
# so production code cannot name one.
#
# WHAT ITS SIBLING HOLDS. A constructor that looks geometric but takes
# the caller's own number or point (a radius, a curvature, a lone point,
# a box's corners) is held by `lever-doors.sh`, at pins that only fall.
#
# WHAT REVIEW HOLDS: a rate passed through `Margin::levered` as if it
# were an arm, and a dimensionless reading levered by hand outside the
# door (`Margin::of(x * arm)`).
#
# WHAT IT COUNTS: every reference in code (comments and string literals
# stripped, `gate_rust_code`) under every crate's src, tests, examples
# and benches, and under demos/ and benches/. The counter is
# `measure_door_census.py`. A `use … as` rename of `Lever` is still
# counted, since the method name is what is matched.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
CENSUS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/measure_door_census.py"

EXTENT_HOME=crates/geom-brep/src/extent.rs
# file count: the items below the home that read the extent's door.
EXTENT_ITEMS=(
  'crates/geom/src/curves.rs 1'
)

BASE_SPECS=('crates/*/**/*.rs' 'demos/**/*.rs' 'benches/**/*.rs')

# The tree's code view, into the file $1 (comments and string literals
# stripped). The view goes through a file, not a shell variable: it is
# the whole tree, and the shell copying it into each reader was most of
# this gate's time. An empty view reads as one empty line.
code_view() {
  local files
  gate_require_crate_sources
  mapfile -t files < <(find crates/*/src crates/*/tests crates/*/examples crates/*/benches demos benches \
    -type f -name '*.rs' -not -path '*/target/*' 2>/dev/null | sort)
  GATE_SCAN_FILES=${#files[@]}
  (gate_rust_code "${files[@]}") > "$1" || return 1
  [ -s "$1" ] || printf '\n' > "$1"
}

# The unsourced levers' census over the code view $1, per file (lib.sh,
# "THE BASE'S CENSUS"). The escape hatches' own definitions are not
# references.
unsourced_census() {
  local view=$1
  shift
  grep -vE '\bfn (unsourced|fixture_lever|fixture)\b' < "$view" \
    | python3 "$CENSUS" - unsourced --per-file --counts=unsourced "$@"
}

census_of_tree() {
  local view
  view=$(mktemp)
  code_view "$view" && unsourced_census "$view"
  local status=$?
  rm -f "$view"
  return "$status"
}

gate() {
  local report code doors item path want got
  local now=$GATE_VIEW_FILE.census-now raised=$GATE_VIEW_FILE.raised
  local base_note="no base given (GATE_BASE unset), so no count was compared with one"
  local based=false
  gate_base_census_start "${BASE_SPECS[@]}" && based=true
  code=$GATE_VIEW_FILE.code
  if ! code_view "$code"; then
    gate_error "$(gate_name): could not read the sources under $PWD — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  # The door's references: its definition is not one.
  doors=$(grep -E '\bof_consumed_extent\b' < "$code" | grep -vE '\bfn of_consumed_extent\b' \
    | grep -v "^$EXTENT_HOME:" || true)
  for item in "${EXTENT_ITEMS[@]}"; do
    read -r path want <<<"$item"
    got=$(grep -c "^$path:" <<<"$doors" || true)
    if [[ $got != "$want" ]]; then
      gate_error "Lever::of_consumed_extent is read $got time(s) in $path, pinned at $want: the item below the extent's home moved"
      exit 1
    fi
    doors=$(grep -v "^$path:" <<<"$doors" || true)
  done
  if [[ -n $doors ]]; then
    cut -d: -f1,2 <<<"$doors"
    gate_error "Lever::of_consumed_extent is read outside the extent's home: build the lever from a geom_brep::Reach or ExtentBall read, a curvature arm or the session box"
    exit 1
  fi
  if ! unsourced_census "$code" --reasons '--marker=// Unsourced lever:' > "$now"; then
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
  local failed=0
  if grep -q '^UNREASONED ' <<<"$report"; then
    grep '^UNREASONED ' <<<"$report"
    gate_error "an unsourced lever with no reason: put a '// Unsourced lever: …' line on the call or above it in the same statement, saying what the arm is and why it fits no source"
    failed=1
  fi
  if [ -s "$raised" ]; then
    cat "$raised"
    gate_error "a file holds more unsourced levers than at the merge base (above): the unsourced doors are to be deleted, so build the lever from a source (a geom_brep::Reach or ExtentBall read, a curvature arm or the session box). A file moved by git keeps its base count; a file split from another names it (\`// census-origin: OLD_PATH\`), and its count is summed with the origin's"
    failed=1
  fi
  [ "$failed" -eq 0 ] || exit 1
  gate_ok "the extent's door in its home and its pinned items; the unsourced levers each with its reason ($(sed -n 's/^TOTAL //p' <<<"$report") sites; $base_note)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom/src"
  printf 'pub fn spiric() -> f64 { Lever::of_consumed_extent(1.0).length() }\n' \
    > "$1/crates/geom/src/curves.rs"
}

REASONED_SITE='pub fn v(x: f64) -> f64 {\n    // Unsourced lever: a probe length no geometry names.\n    Margin::levered(x, Lever::unsourced(2.0)).value()\n}\n'

# The fixture as a repository whose one commit is the base GATE_BASE=HEAD
# names; a case planted after it is the change.
commit_base() {
  git -C "$1" init -q
  git -C "$1" add -A
  git -C "$1" -c user.name=gate -c user.email=gate@localhost commit -qm base
}

plant_reasoned() {
  # shellcheck disable=SC2059
  printf "$REASONED_SITE" >> "$1/crates/clean/src/lib.rs"
}

plant_unreasoned() {
  printf 'pub fn w(x: f64) -> f64 { Margin::levered(x, Lever::unsourced(2.0)).value() }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

# A reasoned site in the base.
plant_base() {
  plant_reasoned "$1"
  commit_base "$1"
}

# A second reasoned site in the same file: the file's count rose.
plant_raised() {
  plant_base "$1"
  printf '// Unsourced lever: a probe.\npub fn u(c: P) -> B { ExtentBall::unsourced(c, 1.0) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

# The base's site swapped into another file: that file's count rose.
plant_swapped_file() {
  plant_base "$1"
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/clean/src/lib.rs"
  mkdir -p "$1/crates/clean/src/other"
  # shellcheck disable=SC2059
  printf "$REASONED_SITE" > "$1/crates/clean/src/other/mod.rs"
}

# The base's site gone, and nothing else edited.
plant_fallen() {
  plant_base "$1"
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/clean/src/lib.rs"
}

# The base's file moved by git: its count follows it.
plant_moved() {
  plant_base "$1"
  git -C "$1" mv crates/clean/src/lib.rs crates/clean/src/moved.rs
}

# An unreasoned site already in the base: not a rise, and still red.
plant_unreasoned_in_base() {
  plant_unreasoned "$1"
  commit_base "$1"
}

plant_extent_door_outside_home() {
  printf 'pub fn v(x: f64) -> Lever<f64> { Lever::of_consumed_extent(x) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_second_door_in_an_item() {
  printf 'pub fn w() -> f64 { Lever::of_consumed_extent(2.0).length() }\n' \
    >> "$1/crates/geom/src/curves.rs"
}

plant_repo_without_base() { git -C "$1" init -q; }

gate_selftest() {
  unset GATE_BASE
  gate_selftest_clean
  gate_selftest_without_tool python3 "the counter failed"
  gate_selftest_passes "a new reasoned site with no base to compare (GATE_BASE unset)" plant_reasoned
  gate_selftest_case "with no reason" plant_unreasoned
  gate_selftest_case "outside the extent's home" plant_extent_door_outside_home
  gate_selftest_case "the item below the extent's home moved" plant_second_door_in_an_item
  export GATE_BASE=HEAD
  gate_selftest_passes "the fixture against itself as the base" commit_base
  gate_selftest_passes "a reasoned site at its base count" plant_base
  gate_selftest_case --also "RAISED unsourced crates/clean/src/lib.rs: 1 -> 2" "more unsourced levers than at the merge base" plant_raised
  gate_selftest_case --also "RAISED unsourced crates/clean/src/other/mod.rs: 0 -> 1" "more unsourced levers than at the merge base" plant_swapped_file
  gate_selftest_passes "a site gone, with nothing else edited" plant_fallen
  gate_selftest_passes "a file git moved, its base count under the new path" plant_moved
  gate_selftest_case "with no reason" plant_unreasoned_in_base
  gate_selftest_main_merge plant_reasoned "more unsourced levers than at the merge base" \
    "RAISED unsourced crates/clean/src/lib.rs: 0 -> 1" "RAISED unsourced crates/clean/src/lib.rs: 1 -> 2"
  gate_selftest_case "is not a commit" plant_repo_without_base
  unset GATE_BASE
  printf '%s selftest OK: passes a clean fixture, a reasoned site with no base, the fixture against itself, a reasoned site at its base count, a site gone with no other edit and a file git moved; fires on a count above the base, a site swapped into another file, an unreasoned site with or without a base, the extent door outside its home or a second time in a pinned item; refuses a base that is not a commit; diagnoses a counter that cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
