#!/usr/bin/env bash
# angular-cap-one-home.sh — the angular cap is read in one place. ONE
# home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`crates/mesh/README.md` `[mesh.sizing]` and "The mesher's
# other constants"; `work/tesslane/the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn.md`).
# `mesh::sizing::MAX_ANGULAR_TURNS` is applied once: `sizing::turn_step`
# takes the lesser of a theorem's step and the cap, and every angular
# count (a face's lattice through `turn_count`, a chord schedule's
# pieces through `chords::FaceLattice::widths`) reads it from there. A
# step function that caps its own answer, or a count that takes the
# minimum itself, is a second home for the cap, and the cap typed in a
# second place is how its value drifted onto a round fraction of a turn
# unseen. So production code names the constant on two lines: its
# definition and `turn_step`'s minimum.
#
# WHAT IT READS: production code under `crates/*/src` (test modules and
# test-only files skipped, comments and string literals dropped), so a
# test that pins the cap's value, and prose naming it, pass.
#
# WHAT IT DOES NOT SEE: the value spelled without the name (a literal
# `9.0 * PI / 32.0`, or `FRAC_PI_4` reintroduced as a cap), which is the
# shape `[mesh.sizing]`'s "derived numbers are written as derived" holds
# in review; and a second reader of `turn_step` that is not an angular
# count, which is a reading of the rule rather than a spelling of it.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

HOME_FILE=crates/mesh/src/sizing.rs

gate_exact_skip --skip-cfg-test \
  --subject "the angular cap's definition and \`turn_step\`'s minimum, the two lines this gate skips by exact text, are" \
  --repair "If the cap moved, move this skip with it in the same change; if a second line now applies it, route that count through \`sizing::turn_step\` instead of widening the skip." \
  "$HOME_FILE" \
  'const MAX_ANGULAR_TURNS: f64 = (PIECES_PER_TURN + 1.0) / (PIECES_PER_TURN * PIECES_PER_TURN);' \
  '        step.min(geom_core::period::Period::<f64>::angle().length() * MAX_ANGULAR_TURNS)'

gate() {
  gate_require_crate_sources
  gate_production_sources
  gate_exact_skip_subject
  local hits
  hits=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" \
    | gate_grep -E '\bMAX_ANGULAR_TURNS\b' \
    | gate_exact_skip_filter)
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    gate_error "the angular cap is read outside \`mesh::sizing::turn_step\` — count the window through \`turn_count\` or read its width through \`turn_step\`"
    exit 1
  fi
  gate_ok "the angular cap is named only at its definition and in \`mesh::sizing::turn_step\`"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  gate_exact_skip_plant_home "$1"
}

# A step function capping its own answer: the shape `cap_angular` had.
plant_a_second_cap() {
  gate_exact_skip_plant_home "$1"
  printf 'pub(crate) fn capped(step: f64) -> f64 { step.min(core::f64::consts::TAU * MAX_ANGULAR_TURNS) }\n' \
    >> "$1/$HOME_FILE"
}

plant_prose_and_a_test() {
  gate_exact_skip_plant_home "$1"
  {
    printf '/// Counted no wider than [`MAX_ANGULAR_TURNS`].\n'
    printf 'pub fn ok(a: f64) -> f64 { a } // MAX_ANGULAR_TURNS in a trailing comment\n'
    printf '#[cfg(test)]\nmod tests {\n    #[test]\n    fn pins() { assert!(super::MAX_ANGULAR_TURNS > 0.0); }\n}\n'
  } >> "$1/$HOME_FILE"
}

gate_selftest() {
  local want="the angular cap is read outside"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_a_second_cap
  gate_selftest_passes "a doc comment, a trailing comment and a test module naming the cap" plant_prose_and_a_test
  gate_exact_skip_selftest "$want"
  printf '%s selftest OK: passes the cap'"'"'s two sanctioned lines and prose, comments and a test naming it; fires on a second minimum in the cap'"'"'s own file and on the sanctioned lines planted anywhere else; and it stays RED, with a diagnosis, when `grep` itself cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
