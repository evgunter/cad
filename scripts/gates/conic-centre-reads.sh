#!/usr/bin/env bash
# conic-centre-reads.sh — holds the wiring by which every production
# read of a conic's centre doors carries its reason at its site, and the
# census of the centre's datum doors. ONE home; ci.yml's `lint` job runs
# every gate in this directory.
#
# THE RULE it serves (`crates/geom-core/README.md`, "Float rounding"):
# "A conic's position is the point it stores plus two vectors times two
# functions of its parameter, and every reading of where the conic is
# (at a parameter, along it, or of a point against it) is read from
# that position." An ellipse held on its arc derives its centre on each
# read, at its semi-axes' rounding, so a reader that takes the centre as
# a datum states another curve than the one the evaluator draws.
#
# WHO FINDS THE READS: clippy, by type, and not this script.
# `clippy.toml`'s `disallowed-methods` names the doors that hand out the
# centre (`Conic::frame`, `Conic::center`, `Conic::plane`, `Circle::frame`,
# `Ellipse::frame`, `Curve3::frame`), the one that reads a point about
# it (`Conic::unit_in_plane`), and the two that take a conic restated on
# a caller's frame (`Curve3::circle_at`, `Cover::arc`), and the three
# that restate a chart image about the conic's centre, its constant
# derived where the conic is held on its arc (`geom_brep::Channel::
# coefficients`, `geom_brep::harmonic_form_of`,
# `geom_brep::Pcurve::harmonic_form`), and the frame mints that square
# raw directions with no decision, and the two doors that hold an ellipse
# at its centre (`Curve3::ellipse`, `Ellipse::new`).
#
# THE MARKER IS THE ATTRIBUTE (`scripts/gates/README.md`, "What a census
# compares the tree against"): the workspace allows the lint, every
# library and binary root denies it outside `cfg(test)`, and a
# production function that reads a door or uses a mint carries
# `#[expect(clippy::disallowed_methods, reason = "...")]`, the reason
# saying why. The lint job's one unforced gating clippy reds a listed use
# in a scope that has no such attribute, and one whose use has gone.
# There is no count of these reads.
#
# THE CENTRE AS A DATUM: the two doors `Centre::axis_line` and
# `Centre::coordinates` have a closed list of callers (Ev, PR 7523): a
# reporter into a centre-form format, or a mint of a new entity's datum.
# The lint job's forced clippy (`--force-warn
# clippy::disallowed_methods`, which reports every use whatever attribute
# sits over it) is read by `scripts/conic_centre_census.py`, which holds
# those two doors' uses per file at `conic-centre-datum.counts`. Those
# pins only fall, and this gate holds that: each is compared with the
# base's (`gate_base_pins_compare`), and a pin that rose, or a file the
# base does not pin, reds. Run the census by hand as its header gives
# it; with the lint job's arguments it is a replay of clippy's cache.
#
# WHAT THIS GATE HOLDS (it runs before any toolchain is installed, so it
# cannot run clippy): that the wiring is there, and the centre doors'
# pins against the base. The doors in `clippy.toml`; the lint job's one
# unforced gating clippy in `.github/workflows/ci.yml`, and
# `--force-warn clippy::disallowed_methods` on every other clippy there,
# with the census step after them; the workspace `allow` and each root's
# `deny` line; the centre doors' pins file.
#
# WHAT THE CENSUS DOES NOT SEE:
#  - a centre restated without the doors: `Curve3::data()` walks the
#    stored point by name; `point_at(θ) + second_derivative_at(θ)` sums
#    it; a whole circle's cover's ball stands at it
#    (`c.cover_over(full turn).ball().0`);
#  - the closures of `Circle::placed`, `Ellipse::mapped` and the two
#    `map_scalar`s, which are handed the STORED frame (for an ellipse
#    the centre or the anchor, with nothing saying which);
#  - a conic rebuilt from a struct another function filled with a
#    centre (`crates/topo/src/boolean/mod.rs`'s `Rim` round trip);
#  - the trait's default `extent_along` and `cover_over`, which read
#    `self.frame()` inside the conic's own module: a kind added that can
#    be held off its centre and does not state its own reads a derived
#    centre there, and nothing reds;
#  - a read through a `Frame` another function was handed;
#  - `demos/`, `benches/` and `tools/`, roots outside the workspace,
#    which allow the lint in their manifests and are not in the census;
#  - a scoped run's unchecked crates: a PR's lint job checks the crates
#    its diff reaches, and both the gating clippy and the census hold
#    those; the unscoped run holds all;
#  - a use under an `#[expect]` written for another listed path in the
#    same scope (`work/ciw/a-disallowed-methods-expect-covers-its-whole-
#    scope-and-all-features-never-compiles-a-not-feature-arm.md`).
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CENTRE_PINS=scripts/gates/conic-centre-datum.counts
CENSUS=scripts/conic_centre_census.py
WORKFLOW=.github/workflows/ci.yml
ARMING='#![cfg_attr(not(test), deny(clippy::disallowed_methods))]'
FORCE='--force-warn clippy::disallowed_methods'
DOORS=(geom::Conic::frame geom::Conic::center geom::Conic::plane geom::Circle::frame geom::Ellipse::frame geom::Curve3::frame geom::Conic::unit_in_plane geom::Curve3::circle_at geom::cover::Cover::arc geom_brep::Channel::coefficients geom_brep::harmonic_form_of geom_brep::Pcurve::harmonic_form geom::Centre::axis_line geom::Centre::coordinates)
# The frame mints, and the two doors that hold an ellipse at its centre, each production use under an `#[expect]` saying why.
MINTS=(geom::Frame::new geom::Curve3::circle geom::Curve3::ellipse geom::Ellipse::new geom::Ellipse::anchored geom_core::RigidMotion::squared geom_core::RigidMotion::squared_about)

gate() {
  local f
  for f in "$CENTRE_PINS" "$CENSUS" "$WORKFLOW" clippy.toml Cargo.toml; do gate_require_file "$f"; done
  local bad=0 door root
  for door in "${DOORS[@]}" "${MINTS[@]}"; do
    if ! grep -qF "path = \"$door\"" clippy.toml; then
      printf 'clippy.toml: disallowed-methods does not name %s\n' "$door"
      bad=1
    fi
  done
  # The lint job's step runs ONE unforced gating clippy over $SCOPE
  # (libraries and binaries, every feature, `-D warnings`), where each root's deny
  # reds a listed path no `#[expect]` covers, and every other invocation
  # carries the flag, which reports each use whatever attribute sits over
  # it, for the censuses; the census reads one of those. Each is a line of
  # its own whose exit code the step takes (a `|| ...` on the gating line is red).
  local all forced gating census
  all=$(grep -cE '^\s*cargo clippy \$SCOPE ' "$WORKFLOW" || true)
  forced=$(grep -E '^\s*cargo clippy \$SCOPE ' "$WORKFLOW" | grep -cF -- "$FORCE" || true)
  gating=$(grep -cxE '\s*cargo clippy \$SCOPE( --target-dir "\$[A-Z]+")? --lib --bins --all-features -- -D warnings' "$WORKFLOW" || true)
  census=$(grep -cF "python3 $CENSUS --check" "$WORKFLOW" || true)
  if [ "$gating" != 1 ] || [ "$forced" -lt 1 ] || [ "$all" != "$((forced + 1))" ] || [ "$census" -lt 1 ]; then
    printf '%s: the lint job does not run one unforced gating clippy on $SCOPE and the rest with %s, piping one to %s --check (%s invocation(s), %s gating, %s with the flag, %s census)\n' \
      "$WORKFLOW" "$FORCE" "$CENSUS" "$all" "$gating" "$forced" "$census"
    bad=1
  fi
  if ! grep -qxF 'disallowed_methods = "allow"' Cargo.toml; then
    printf 'Cargo.toml: [workspace.lints.clippy] does not allow disallowed_methods (the roots arm it)\n'
    bad=1
  fi
  local roots=()
  mapfile -t roots < <(find crates \( -path '*/src/lib.rs' -o -path '*/src/main.rs' -o -path '*/src/bin/*.rs' \) -type f -print 2>/dev/null | sort)
  if [ "${#roots[@]}" -eq 0 ]; then
    gate_error "$(gate_name): no library or binary root under crates/ in $PWD, so the scan read nothing, which is not a pass"
    exit 1
  fi
  GATE_SCAN_FILES=${#roots[@]}
  for root in "${roots[@]}"; do
    if ! grep -qxF "$ARMING" "$root"; then
      printf '%s: does not carry %s\n' "$root" "$ARMING"
      bad=1
    fi
  done
  if grep -vE '^(#.*|crates/[^ ]+\.rs [1-9][0-9]*)$' "$CENTRE_PINS" | grep -q .; then
    printf '%s: a line that is neither a comment nor "<file> <count>"\n' "$CENTRE_PINS"
    bad=1
  fi
  if [ "$bad" -ne 0 ]; then
    gate_error "the census of a conic's centre reads is not wired (above): the unforced gating clippy reds a door read with no #[expect] saying why, and $CENSUS holds the centre's datum doors at $CENTRE_PINS under $FORCE; without the doors, the flag, the census step or a root's deny line a new read of a derived centre lands unseen"
    exit 1
  fi
  local held
  held=$(centre_pins_against_base)
  gate_ok "the census of a conic's centre reads is wired: the doors and mints, the lint job's one unforced gating clippy and the forced lint on the rest, the census step, and the deny line in every library and binary root; $held"
}

# The centre doors' pins against the base's (`gate_base_pins_compare`): a
# pin that rose, or a file the base does not pin, is a caller added to
# the closed list, and reds. Prints the clause the green line carries.
centre_pins_against_base() {
  if ! gate_base_require; then
    printf 'the centre doors pins compared with nothing (GATE_BASE unset)'
    return
  fi
  if ! gate_base_holder "$CENTRE_PINS" > /dev/null; then
    printf 'the centre doors pins are new against the base (this change sets them)'
    return
  fi
  local raised=$GATE_VIEW_FILE.raised
  gate_base_pins_compare "$CENTRE_PINS" centre_pin_counts "$raised"
  if [ -s "$raised" ]; then
    cat "$raised" >&2
    gate_error "a pin of the centre doors rose (above): their callers are a closed list, a reporter into a centre-form format or a mint of a new entity's datum, and a pin only falls; a decision reads the conic's position, not its centre"
    exit 1
  fi
  printf 'no pin of the centre doors above %s' "$GATE_BASE_READ"
}

# Each pin as `gate_base_pins_compare` reads it; a line that is no count, or a
# file pinned twice, is refused, since a sum of two could excuse a rise.
centre_pin_counts() {
  awk '/^#/ { next }
    $0 !~ /^[^ ]+ [0-9]+$/ || $1 in seen { print "not one count of one file: " $0 > "/dev/stderr"; exit 1 }
    { seen[$1]; print "COUNT centre", $2, $1 }' "$1"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom/src" "$1/scripts/gates" "$1/.github/workflows"
  {
    printf 'disallowed-methods = [\n'
    local door
    for door in "${DOORS[@]}" "${MINTS[@]}"; do printf '    { path = "%s", reason = "r" },\n' "$door"; done
    printf ']\n'
  } > "$1/clippy.toml"
  printf '[workspace.lints.clippy]\ndisallowed_methods = "allow"\n' > "$1/Cargo.toml"
  local root
  while read -r root; do
    printf '%s\n' "$ARMING" >> "$root"
  done < <(find "$1/crates" -path '*/src/lib.rs' -type f)
  printf '%s\n' "$ARMING" > "$1/crates/geom/src/lib.rs"
  printf '# pins\ncrates/geom/src/writer.rs 2\n' > "$1/$CENTRE_PINS"
  git -C "$1" init -q
  git -C "$1" add -A
  git -C "$1" update-ref refs/gate-base "$(git -C "$1" write-tree)"
  printf '# census\n' > "$1/$CENSUS"
  {
    printf '          cargo clippy $SCOPE --lib --bins --all-features -- -D warnings\n'
    printf '          cargo clippy $SCOPE --all-targets --message-format=json -- -D warnings %s \\\n' "$FORCE"
    printf '            | python3 %s --check\n' "$CENSUS"
  } > "$1/$WORKFLOW"
}

plant_flag_dropped() {
  printf '          cargo clippy $SCOPE --lib --bins --message-format=json\n' >> "$1/$WORKFLOW"
}

# The gating invocation forced: every listed use then warns, annotated or
# not, and `-D warnings` does not raise it, so nothing reds a site that
# says nothing.
plant_gating_forced() {
  sed -i "s|--all-features -- -D warnings\$|--all-features -- -D warnings $FORCE|" "$1/$WORKFLOW"
}

plant_census_dropped() {
  grep -vF "$CENSUS" "$1/$WORKFLOW" > "$1/$WORKFLOW.new"
  mv "$1/$WORKFLOW.new" "$1/$WORKFLOW"
}

plant_unarmed_root() {
  printf 'pub fn f() {}\n' > "$1/crates/geom/src/lib.rs"
}

plant_unarmed_bin() {
  mkdir -p "$1/crates/geom/src/bin"
  printf 'fn main() {}\n' > "$1/crates/geom/src/bin/tool.rs"
}

plant_door_dropped() {
  grep -v 'geom::Ellipse::frame' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

plant_image_door_dropped() {
  grep -v 'geom_brep::Channel::coefficients' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

plant_centre_pin_malformed() {
  printf 'crates/geom/src/writer.rs one\n' >> "$1/$CENTRE_PINS"
}

plant_centre_pin_twice() {
  printf 'crates/geom/src/writer.rs 1\n' >> "$1/$CENTRE_PINS"
}

plant_base_pin_malformed() {
  plant_centre_pin_malformed "$1"
  git -C "$1" add -A
  git -C "$1" update-ref refs/gate-base "$(git -C "$1" write-tree)"
  plant_centre_pin_fell "$1"
}

plant_centre_pin_raised() {
  printf '# pins\ncrates/geom/src/writer.rs 3\n' > "$1/$CENTRE_PINS"
}

plant_centre_pin_up() {
  awk '$1 !~ /^#/ { $2++ } { print }' "$1/$CENTRE_PINS" > "$1/$CENTRE_PINS.new"
  mv "$1/$CENTRE_PINS.new" "$1/$CENTRE_PINS"
}

plant_centre_caller_added() {
  printf 'crates/geom/src/reader.rs 1\n' >> "$1/$CENTRE_PINS"
}

plant_centre_pin_fell() {
  printf '# pins\ncrates/geom/src/writer.rs 1\n' > "$1/$CENTRE_PINS"
}

plant_centre_pins_new() {
  git -C "$1" rm -q --cached "$CENTRE_PINS"
  git -C "$1" update-ref refs/gate-base "$(git -C "$1" write-tree)"
}

plant_nothing() { :; }

plant_centre_door_dropped() {
  grep -v 'geom::Centre::coordinates' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

plant_mint_dropped() {
  grep -v 'geom_core::RigidMotion::squared_about"' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

gate_selftest() {
  local want="the census of a conic's centre reads is not wired"
  export GATE_BASE=refs/gate-base
  gate_selftest_clean
  GATE_BASE="" gate_selftest_passes "no base given (an unscoped run)" plant_nothing
  gate_selftest_passes "a fallen pin of the centre doors" plant_centre_pin_fell
  gate_selftest_passes "pins of the centre doors the base does not hold yet" plant_centre_pins_new
  gate_selftest_case --also "RAISED centre crates/geom/src/writer.rs: 2 -> 3" "a pin of the centre doors rose" plant_centre_pin_raised
  gate_selftest_case --also "RAISED centre crates/geom/src/reader.rs: 0 -> 1" "a pin of the centre doors rose" plant_centre_caller_added
  gate_selftest_case --also "not one count of one file: crates/geom/src/writer.rs 1" "could not be read" plant_centre_pin_twice
  gate_selftest_case --also "not one count of one file: crates/geom/src/writer.rs one" "could not be read" plant_base_pin_malformed
  gate_selftest_main_merge plant_centre_pin_up "a pin of the centre doors rose" \
    "RAISED centre crates/geom/src/writer.rs: 3 -> 5" "RAISED centre crates/geom/src/writer.rs: 5 -> 6"
  gate_selftest_case "$want" plant_flag_dropped
  gate_selftest_case "$want" plant_gating_forced
  gate_selftest_case "$want" plant_census_dropped
  gate_selftest_case "$want" plant_unarmed_root
  gate_selftest_case "$want" plant_unarmed_bin
  gate_selftest_case "$want" plant_door_dropped
  gate_selftest_case "$want" plant_image_door_dropped
  gate_selftest_case "$want" plant_mint_dropped
  gate_selftest_case "$want" plant_centre_door_dropped
  gate_selftest_case "$want" plant_centre_pin_malformed
  python3 "$GATE_REPO_ROOT/$CENSUS" --selftest
  printf '%s selftest OK: passes a clean fixture; fires on a second clippy invocation without the forced lint, on the gating invocation forced, a missing census step, a library and a binary root without the deny line, a door (the centre doors included) or a frame mint dropped from clippy.toml, a malformed pin of the centre doors, a file pinned twice, a malformed pin in the base, and a pin of the centre doors raised or added against the base (passing one that fell, one the base does not hold yet, and no base); the census script passed its own\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
