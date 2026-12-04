#!/usr/bin/env bash
# system-libm-calls.sh — holds the wiring of the census of production
# calls into the system libm. ONE home; ci.yml's `lint` job runs every
# gate in this directory.
#
# THE RULE (D9): the kernel's transcendentals are the pure-Rust `libm`
# crate's, because a system libm differs between platforms and glibc
# versions in the last ulp. std's inexact float functions call the
# system's, so production code in this workspace reads none of them.
# Trig at `f64` is `geom_core::Real`'s (`Real::sin(x)`, whose `f64`
# impl is `libm`'s, and the one spelling: `libm`'s own trig is
# disallowed outside that impl); every other transcendental is
# `libm`'s (`libm::hypot(a, b)`, `libm::pow`, `libm::log`, ...).
#
# EXACT, AND NOT LISTED: `sqrt` and `mul_add` (IEEE 754 correctly
# rounded: one answer on every conforming machine), `powi` (compiler-rt
# repeated multiplication, linked into the binary, not the system libm),
# `floor`/`ceil`/`round`/`trunc`/`fract`/`abs`/`copysign`/`%`
# (exact), `recip`/`to_degrees`/`to_radians` (one IEEE operation).
#
# WHO COUNTS THE CALLS: clippy, by type, and not this script.
# `clippy.toml` disallows the inexact functions on `f64` and `f32` and
# `libm`'s trig; the lint job's clippy runs with `--force-warn
# clippy::disallowed_methods`, and `scripts/system_libm_census.py`
# reads its diagnostics and holds the production calls at zero outside
# `Real`'s `f64` impl. A plain `cargo clippy` reds the same calls
# through each library root's deny line (`conic-centre-reads.sh` holds
# those), which is what holds viewer's `app` feature in the viewer job.
# The census's header says how it tells fixture code from library code
# and what it cannot see.
#
# WHAT THIS GATE HOLDS (it runs before any toolchain is installed, so it
# cannot run clippy): that the wiring is there. Every function in
# clippy.toml at both widths and `libm`'s trig; the census step in
# `.github/workflows/ci.yml`; the census's own selftest.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CENSUS=scripts/system_libm_census.py
WORKFLOW=.github/workflows/ci.yml
INEXACT=(sin cos tan asin acos atan atan2 sin_cos sinh cosh tanh asinh acosh atanh exp exp2 exp_m1 ln log log2 log10 ln_1p powf cbrt hypot)
LIBM_TRIG=(sin cos tan asin acos atan atan2 sincos)

gate() {
  local f
  for f in "$CENSUS" "$WORKFLOW" clippy.toml; do gate_require_file "$f"; done
  local bad=0 fn width
  for width in f64 f32; do
    for fn in "${INEXACT[@]}"; do
      if ! grep -qF "path = \"$width::$fn\"" clippy.toml; then
        printf 'clippy.toml: disallowed-methods does not name %s::%s\n' "$width" "$fn"
        bad=1
      fi
    done
  done
  for fn in "${LIBM_TRIG[@]}"; do
    if ! grep -qF "path = \"libm::$fn\"" clippy.toml; then
      printf 'clippy.toml: disallowed-methods does not name libm::%s\n' "$fn"
      bad=1
    fi
  done
  if ! grep -qF "python3 $CENSUS --check" "$WORKFLOW"; then
    printf '%s: the lint job does not run %s --check on its clippy diagnostics\n' "$WORKFLOW" "$CENSUS"
    bad=1
  fi
  GATE_SCAN_FILES=2
  if [ "$bad" -ne 0 ]; then
    gate_error "the census of system-libm calls is not wired (above): clippy reports the calls under clippy.toml's entries and $CENSUS holds them at zero; without an entry or the census step a new call into the system libm lands unseen"
    exit 1
  fi
  gate_ok "the census of system-libm calls is wired: every inexact float function at f64 and f32 and libm's trig in clippy.toml, and the census step on the lint job's clippy"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts" "$1/.github/workflows"
  {
    printf 'disallowed-methods = [\n'
    local width fn
    for width in f64 f32; do
      for fn in "${INEXACT[@]}"; do printf '    { path = "%s::%s", reason = "r" },\n' "$width" "$fn"; done
    done
    for fn in "${LIBM_TRIG[@]}"; do printf '    { path = "libm::%s", reason = "r" },\n' "$fn"; done
    printf ']\n'
  } > "$1/clippy.toml"
  printf '# census\n' > "$1/$CENSUS"
  printf '          python3 %s --check < "$DIAGNOSTICS" || status=1\n' "$CENSUS" > "$1/$WORKFLOW"
}

plant_census_dropped() {
  printf 'jobs: {}\n' > "$1/$WORKFLOW"
}

plant_entry_dropped() {
  grep -vF '"f64::hypot"' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

plant_f32_dropped() {
  grep -vF '"f32::powf"' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

plant_libm_trig_dropped() {
  grep -vF '"libm::atan2"' "$1/clippy.toml" > "$1/clippy.toml.new"
  mv "$1/clippy.toml.new" "$1/clippy.toml"
}

gate_selftest() {
  local want="the census of system-libm calls is not wired"
  gate_selftest_clean
  gate_selftest_case "$want" plant_census_dropped
  gate_selftest_case "$want" plant_entry_dropped
  gate_selftest_case "$want" plant_f32_dropped
  gate_selftest_case "$want" plant_libm_trig_dropped
  python3 "$GATE_REPO_ROOT/$CENSUS" --selftest
  printf '%s selftest OK: passes a clean fixture; fires on a missing census step, an f64 entry, an f32 entry or a libm trig entry dropped from clippy.toml; the census script passed its own\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
