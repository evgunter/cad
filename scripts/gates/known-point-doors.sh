#!/usr/bin/env bash
# known-point-doors.sh — who hands geometry to the constructors that
# place points known on a reach. ONE home; ci.yml's `lint` job runs every
# gate in this directory.
#
# THE RULE (`crates/geom-core/README.md`, "Float rounding", the consumed
# extent): a point is known on a reach only where its construction
# places it (a vertex, a point of an edge's carrier inside its span, or a
# point of the whole carrier of a face with no boundary), never where a
# caller computes it. `geom_brep::KnownPoint` has no constructor outside
# `extent.rs`, so a reader cannot make one; what the type cannot hold is
# what a caller hands the three constructors that place them:
# `Reach::of_span` (a carrier and its span), `Reach::of_face_region` (a
# face's cover, its vertices, its edges) and `Reach::of_closed_face` (a
# face's cover and its carrier). A caller that hands them a point that
# is no vertex, or a carrier that is no edge's, places a point the
# extent does not hold.
#
# WHAT THIS GATE HOLDS: every reference to the three names, PINNED PER
# FILE (`known-point-doors.counts`), so a new caller, or a caller moved
# to another file, moves a pin where a reviewer reads it.
#
# WHAT IT COUNTS: every reference in code (comments and string literals
# stripped, `gate_rust_code`) under every crate's src, tests, examples
# and benches, and under demos/ and benches/, by its bare method name:
# a path, an alias of `Reach` or a `use … as` rename still spells it.
# The definitions in `extent.rs` are not references.
#
# WHAT IT CANNOT SEE: a method of another type that shares one of the
# names (none today) is counted with them; a macro that builds the name.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
CENSUS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/measure_door_census.py"

BASELINE=scripts/gates/known-point-doors.counts

gate() {
  gate_require_file "$BASELINE"
  gate_require_crate_sources
  local files code report
  mapfile -t files < <(find crates/*/src crates/*/tests crates/*/examples crates/*/benches demos benches \
    -type f -name '*.rs' -not -path '*/target/*' 2>/dev/null | sort)
  GATE_SCAN_FILES=${#files[@]}
  code=$GATE_VIEW_FILE.code
  if ! (gate_rust_code "${files[@]}") > "$code"; then
    gate_error "$(gate_name): could not read the sources under $PWD — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  [ -s "$code" ] || printf '\n' > "$code"
  if ! report=$(grep -vE '\bfn (of_span|of_face_region|of_closed_face)\b' < "$code" \
    | python3 "$CENSUS" "$BASELINE" of_span of_face_region of_closed_face --per-file); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if grep -qE '^(ROSE|FELL) ' <<<"$report"; then
    grep -E '^(ROSE|FELL) ' <<<"$report"
    gate_error "the callers of the reach's point-placing constructors moved — a caller hands them the geometry whose points the reach then knows: read what it hands them, then set $BASELINE to the new per-file counts in the change that moves them"
    exit 1
  fi
  gate_ok "the reach's point-placing constructors are called at their per-file pins ($(sed -n 's/^TOTAL //p' <<<"$report") references)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates"
  printf '# file count\n' > "$1/$BASELINE"
}

plant_pinned() {
  printf 'crates/clean/src/lib.rs 1\n' >> "$1/$BASELINE"
  printf 'pub fn r(c: C) -> R { Reach::of_span(&c, (0.0, 1.0)).unwrap() }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_new_caller() {
  printf 'pub fn r(c: C, v: &[P]) -> R { geom_brep::Reach::of_face_region(c, v, &[]) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_aliased() {
  printf 'use geom_brep::Reach as Held;\npub fn r(c: C, s: &S) -> R { Held::of_closed_face(c, s) }\n' \
    >> "$1/crates/clean/src/lib.rs"
}

plant_moved_file() {
  printf 'crates/clean/src/lib.rs 1\n' >> "$1/$BASELINE"
  mkdir -p "$1/crates/clean/tests"
  printf 'fn t(c: C) { let _ = Reach::of_span(&c, (0.0, 1.0)); }\n' > "$1/crates/clean/tests/t.rs"
}

plant_definition() {
  printf 'impl R { pub fn of_span(c: C, s: (f64, f64)) -> Self { todo!() } }\n' >> "$1/crates/clean/src/lib.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_without_tool python3 "the counter failed"
  gate_selftest_passes "a caller at its pin" plant_pinned
  gate_selftest_passes "a definition, which is no reference" plant_definition
  gate_selftest_case "constructors moved" plant_new_caller
  gate_selftest_case "constructors moved" plant_aliased
  gate_selftest_case "constructors moved" plant_moved_file
  printf '%s selftest OK: passes a clean tree, a caller at its pin and a definition; fires on a new caller, one through an alias of Reach, and a pinned caller moved to another file; diagnoses a counter that cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
