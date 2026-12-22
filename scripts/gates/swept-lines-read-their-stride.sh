#!/usr/bin/env bash
# swept-lines-read-their-stride.sh — no sweep door reads a line's
# direction or extent off its two points. ONE home; ci.yml's `lint` job
# runs every gate in this directory.
#
# THE RULE (`crates/profile/README.md`, the line's stride; DESIGN E12's
# principle as `work/boxfinish/a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners.md`
# settles it). A validated line records its director and its signed
# length together (`profile::Stride`), minted once so that its start
# plus its length along its director is its end. A door that reads the
# line's chord again (`b − a`, divided by its own length or projected
# on the director) re-spells what the mint already wrote, and a second
# spelling of one quantity is what loses the tier's identities: an
# axis side's wall then carries its box's width, and a projection span
# folds only under the square-root rule.
#
# THE SCAN is the production code of `crates/sweep/src` (`lib.sh`'s
# reader, `#[cfg(test)]` items dropped) in the statement view, so a
# difference rustfmt wraps over lines is one record. A segment's chord
# is a site in three spellings: the traversal's accessors
# (`seg.b() - seg.a()`), its fields (`s.b - s.a`), and a validated
# segment's (`s.end - s.start`). There is no exemption: a door that
# needs a point along a line reads it as `stride.part(f).end_from(a)`.
#
# The chord is also matched with its operands reversed (`s.a - s.b`),
# read as a distance (`s.a.distance(s.b)`), and component by component
# (`s.b.x - s.a.x`).
#
# KNOWN GAPS. What a token scan cannot see: the two points bound to
# other names first (`let (p, q) = (s.a, s.b); q - p`); the two points
# through a function first (`frame.axial(s.b) - frame.axial(s.a)`, which
# `revolve::axis`'s line wall reads on purpose: the wall passes through
# both stored vertices, and a collapsed run's stride misses the last);
# the two points placed first (`place(b) - q_from`); a chord read
# through a helper outside this crate; a reader in another crate
# (`editor-core`, `topo`), whose segments are not the sweep's; and a
# `lerp` between the two points.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

SWEEP=crates/sweep/src
NAME='[A-Za-z_][A-Za-z0-9_]*(\[[^]]*\])?'
PATH_="$NAME(\\.$NAME)*"
# One segment's two points: the back reference names the same segment
# on both sides, so an offset between two segments' points (the
# cosurface margin's `next.b() - prev.a()`) is no chord.
ACCESSORS="(^|[^A-Za-z0-9_.])($PATH_)\\.b\\(\\)[[:space:]]*-[[:space:]]*\\2\\.a\\(\\)"
FIELDS="(^|[^A-Za-z0-9_.])($PATH_)\\.b[[:space:]]*-[[:space:]]*\\2\\.a([^A-Za-z0-9_(]|$)"
VALIDATED="(^|[^A-Za-z0-9_.])($PATH_)\\.end[[:space:]]*-[[:space:]]*\\2\\.start([^A-Za-z0-9_(]|$)"
# The same chord with its operands reversed, read as a distance, or
# read component by component.
P='(^|[^A-Za-z0-9_.])'
REVERSED="$P($PATH_)\\.a(\\(\\))?[[:space:]]*-[[:space:]]*\\2\\.b(\\(\\))?([^A-Za-z0-9_(]|$)"
REVERSED_VALIDATED="$P($PATH_)\\.start[[:space:]]*-[[:space:]]*\\2\\.end([^A-Za-z0-9_(]|$)"
DISTANCE="$P($PATH_)\\.(a|b)(\\(\\))?\\.distance\\([[:space:]]*\\2\\.(a|b)(\\(\\))?[[:space:]]*\\)"
COMPONENTS="$P($PATH_)\\.(a|b)(\\(\\))?\\.(x|y)[[:space:]]*-[[:space:]]*\\2\\.(a|b)(\\(\\))?\\.(x|y)"
SHAPES=("$ACCESSORS" "$FIELDS" "$VALIDATED" "$REVERSED" "$REVERSED_VALIDATED" "$DISTANCE" "$COMPONENTS")

gate() {
  if [ ! -d "$SWEEP" ]; then
    gate_error "$(gate_name): no $SWEEP under $PWD — the gate scanned nothing, which is not a pass"
    exit 1
  fi
  local files code hits shape
  mapfile -t files < <(find "$SWEEP" -type f -name '*.rs' | sort)
  GATE_SCAN_FILES=${#files[@]}
  if [ "$GATE_SCAN_FILES" -eq 0 ]; then
    gate_error "$(gate_name): no .rs files under $SWEEP — the gate scanned nothing, which is not a pass"
    exit 1
  fi
  code=$GATE_VIEW_FILE.statements
  if ! (gate_rust_code --skip-cfg-test --statements "${files[@]}") > "$code"; then
    gate_error "$(gate_name): the shared Rust reader could not build the statement view, so what it did not match is unknown — that is not a pass"
    exit 1
  fi
  [ -s "$code" ] || printf '\n' > "$code"
  hits=$(for shape in "${SHAPES[@]}"; do gate_grep -E "$shape" < "$code"; done | sort -u)
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    gate_error "a sweep door reads a line's chord off its two points — read its recorded stride (profile::Stride: director(), length(), part(f).end_from(start))"
    exit 1
  fi
  gate_ok "no sweep door reads a line's chord off its two points"
}

plant() { mkdir -p "$1/$SWEEP"; printf '%s\n' "$2" > "$1/$SWEEP/lib.rs"; }

gate_plant_clean() {
  plant "$1" 'pub fn dir(s: S) -> U { s.kind.stride().director() }'
}

plant_accessors() { plant "$1" 'pub fn d(seg: &S) -> V { seg.b() - seg.a() }'; }
plant_indexed() { plant "$1" 'pub fn d(segs: &[S], j: usize) -> V { segs[j].b() - segs[j].a() }'; }
plant_fields() { plant "$1" 'pub fn d(s: S, u: f64) -> P { s.a + (s.b - s.a) * u }'; }
plant_validated() { plant "$1" 'pub fn d(s: &Seg) -> V { UnitVec2::chord(s.end - s.start).0 }'; }
plant_reversed() { plant "$1" 'pub fn d(seg: &S) -> V { seg.a() - seg.b() }'; }
plant_distance() { plant "$1" 'pub fn d(s: S) -> f64 { s.a.distance(s.b) }'; }
plant_components() { plant "$1" 'pub fn d(s: S) -> V { V::new(s.b.x - s.a.x, s.b.y - s.a.y) }'; }
plant_wrapped() {
  plant "$1" $'pub fn d(seg: &S) -> V {\n    UnitVec2::chord(\n        seg.b()\n            - seg.a(),\n    )\n}'
}
plant_tests_and_prose() {
  plant "$1" $'//! A door never reads `seg.b() - seg.a()`.\npub const WHY: &str = "s.b - s.a";\npub fn far(a: P, b: P, c: P) -> V { b - a + (c - b) }\npub fn off(prev: &S, next: &S) -> V { next.b() - prev.a() }\npub fn tab(s: S) -> f64 { s.bb - s.aa }\n#[cfg(test)]\nmod tests {\n    fn t(seg: &S) -> V { seg.b() - seg.a() }\n}'
}

gate_selftest() {
  local want="reads a line's chord off its two points" planter
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  for planter in plant_accessors plant_indexed plant_fields plant_validated plant_wrapped \
    plant_reversed plant_distance plant_components; do
    gate_selftest_case "$want" "$planter"
  done
  gate_selftest_passes "prose, a string literal, bare points, two segments' points, longer field names and a #[cfg(test)] module" plant_tests_and_prose
  printf '%s selftest OK: fires on the accessors (indexed and rustfmt-wrapped), the fields, a validated segment'"'"'s chord, the reversed operands, a distance and the components; passes prose, a string, bare points, two segments'"'"' points, longer names and a test module; stays RED, with a diagnosis, when grep cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
