#!/usr/bin/env bash
# system-libm-calls.sh — holds the wiring of the census of production
# calls into the system libm. ONE home; ci.yml's `lint` job runs every
# gate in this directory.
#
# THE RULE (D9): the kernel's transcendentals are the pure-Rust `libm`
# crate's, because a system libm differs between platforms and glibc
# versions in the last ulp. std's inexact float functions call the
# system's, so no library or binary target of this workspace reads one,
# test-support fixtures included. Trig at `f64` is `geom_core::Real`'s
# (`Real::sin(x)`, whose `f64` impl is `libm`'s); every other
# transcendental is `libm`'s (`libm::hypot(a, b)`, `libm::pow`, ...).
#
# EXACT, AND NOT LISTED: `sqrt` and `mul_add` (IEEE 754 correctly
# rounded: one answer on every conforming machine), `powi` (compiler-rt
# repeated multiplication, linked into the binary, not the system libm),
# `floor`/`ceil`/`round`/`trunc`/`fract`/`abs`/`copysign`/`%` (exact),
# `recip`/`to_degrees`/`to_radians` (one IEEE operation).
#
# THE ONE LIST is `clippy.toml`'s system-libm block. This gate reads it
# and holds its shape: every function at both widths, a `libm::` trig
# entry for every function whose reason sends it to `geom_core::Real`,
# and no fewer functions than THE FLOOR (a function dropped at both
# widths is otherwise unseen; a function std adds is unseen until it is
# listed, and nothing here can see that).
#
# WHO COUNTS THE CALLS: clippy, by type. The lint job runs two
# library-only passes (`--lib --bins`, at default features and at
# `--all-features`) with `--force-warn clippy::disallowed_methods`, and
# `scripts/system_libm_census.py --scope "$SCOPE"` holds every call they
# report at zero outside `real.rs` and its certification sites. Its
# header says what it cannot see.
#
# THE TWO JOBS THE LINT JOB DOES NOT COVER run the same forced pass
# through the same census: the viewer job (the `app` feature, natively and
# at wasm32; an unscoped lint job excludes the viewer), and
# `interval-transcendentals`' own, a root outside the workspace, where the
# two modules that pad `libm`'s trig are allowed it by name. So no
# attribute hides a call from every census, and nothing counts the
# attributes.
#
# THE SCOPE RULE the census reads (`-p NAME` is `crates/NAME/`): every
# package under `crates/` is named as its directory.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CENSUS=scripts/system_libm_census.py
WORKFLOW=.github/workflows/ci.yml
INTERVAL_WORKFLOW=.github/workflows/interval.yml
FLOOR=25

gate() {
  local f
  for f in "$CENSUS" "$WORKFLOW" "$INTERVAL_WORKFLOW" clippy.toml; do gate_require_file "$f"; done
  local report
  if ! report=$(python3 - "$WORKFLOW" "$INTERVAL_WORKFLOW" "$CENSUS" "$FLOOR" <<'PY'
import collections, glob, os, re, sys

workflow, interval_workflow, census, floor = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
bad = []
toml = open("clippy.toml").read()
entries = re.findall(r'path = "(f64|f32|libm)::(\w+)", reason = "([^"]*)"', toml)
widths = collections.defaultdict(set)
real = set()
for width, fn, reason in entries:
    if width in ("f64", "f32"):
        widths[fn].add(width)
        if width == "f64" and "geom_core::Real::" in reason:
            real.add(fn)
libm_trig = {fn for width, fn, _ in entries if width == "libm"}
for fn, w in sorted(widths.items()):
    if w != {"f64", "f32"}:
        bad.append(f"clippy.toml: {fn} is listed at {sorted(w)} only, not at f64 and f32")
for fn in sorted(real):
    name = "sincos" if fn == "sin_cos" else fn
    if name not in libm_trig:
        bad.append(f"clippy.toml: f64::{fn} is sent to geom_core::Real, and libm::{name} is not listed")
if len(widths) < floor:
    bad.append(f"clippy.toml: {len(widths)} system-libm functions listed, below the floor of {floor}")

FORCED = "--lib --bins --message-format=json -- --force-warn clippy::disallowed_methods"
# A pass, and the census that reads it: the lint job's two passes are
# gathered in a file the census reads, the others pipe into it.
wired = [
    (workflow, "the lint job", f"cargo clippy $SCOPE --target-dir \"$DEFAULTS\" {FORCED}", None),
    (workflow, "the lint job", "--lib --bins --examples --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods", None),
    (workflow, "the lint job", f'python3 {census} --check --scope "$SCOPE"', None),
    (workflow, "the viewer job", f"cargo clippy -p viewer --features app {FORCED}", f'python3 {census} --check --scope "-p viewer"'),
    (workflow, "the viewer job", f"cargo clippy -p viewer --features app --target wasm32-unknown-unknown {FORCED}", f'python3 {census} --check --scope "-p viewer"'),
    (interval_workflow, "the backend's job", f"cargo clippy {FORCED}", f'python3 ../{census} --check --scope "--manifest-path interval-transcendentals/Cargo.toml"'),
]
for path, job, run, into in wired:
    # A continued line is one command.
    flow = re.sub(r"\\\n\s*", "", open(path).read())
    want = run if into is None else f"{run} | {into}"
    if want not in flow:
        bad.append(f"{path}: {job} does not run `{want}`")

files = glob.glob("crates/*/src/**/*.rs", recursive=True)
for manifest in sorted(glob.glob("crates/*/Cargo.toml")):
    m = re.search(r'^name\s*=\s*"([^"]+)"', open(manifest).read(), re.M)
    d = os.path.basename(os.path.dirname(manifest))
    if not m or m.group(1) != d:
        bad.append(f"{manifest}: package name is not its directory's ({d}), which the census's scope rule reads")
print("\n".join(bad))
print(f"SCANNED {len(files)}")
PY
  ); then
    gate_reader_died_refusal "the reader" 1
  fi
  GATE_SCAN_FILES=$(printf '%s\n' "$report" | sed -n 's/^SCANNED //p')
  local hits
  hits=$(printf '%s\n' "$report" | grep -v '^SCANNED ' || true)
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    gate_error "the census of system-libm calls is not wired (above): clippy reports the calls under clippy.toml's list, and the forced library-only passes of the lint job, the viewer job and interval-transcendentals' own job feed $CENSUS"
    exit 1
  fi
  gate_ok "the census of system-libm calls is wired: clippy.toml's list at both widths with libm's trig for Real's, the forced library-only passes and the census in the lint job, the viewer job and interval-transcendentals' own, and every package named as its directory"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates" "$1/.github/workflows" "$1/crates/clean"
  printf '[package]\nname = "clean"\n' > "$1/crates/clean/Cargo.toml"
  {
    printf 'disallowed-methods = [\n'
    local i
    for i in $(seq 1 $((FLOOR - 1))); do
      printf '    { path = "f64::fn%s", reason = "the system libm (D9): libm::fn%s" },\n' "$i" "$i"
      printf '    { path = "f32::fn%s", reason = "the system libm (D9): libm::fn%sf" },\n' "$i" "$i"
    done
    printf '    { path = "f64::sin", reason = "the system libm (D9): geom_core::Real::sin" },\n'
    printf '    { path = "f32::sin", reason = "the system libm (D9): libm::sinf" },\n'
    printf '    { path = "libm::sin", reason = "trig at f64 is Real'"'"'s" },\n'
    printf ']\n'
  } > "$1/clippy.toml"
  printf '# census\n' > "$1/$CENSUS"
  local forced='--lib --bins --message-format=json -- --force-warn clippy::disallowed_methods'
  {
    printf '          cargo clippy $SCOPE --target-dir "$DEFAULTS" %s >> "$LIBRARIES"\n' "$forced"
    printf '          cargo clippy $SCOPE --lib --bins --examples --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods >> "$LIBRARIES"\n'
    printf '          python3 %s --check --scope "$SCOPE" --tests "$DIAGNOSTICS" < "$LIBRARIES" || status=1\n' "$CENSUS"
    printf '          cargo clippy -p viewer --features app %s \\\n            | python3 %s --check --scope "-p viewer"\n' "$forced" "$CENSUS"
    printf '          cargo clippy -p viewer --features app --target wasm32-unknown-unknown %s \\\n            | python3 %s --check --scope "-p viewer"\n' "$forced" "$CENSUS"
  } > "$1/$WORKFLOW"
  printf '          cargo clippy %s \\\n            | python3 ../%s --check --scope "--manifest-path interval-transcendentals/Cargo.toml"\n' "$forced" "$CENSUS" > "$1/$INTERVAL_WORKFLOW"
}

plant_census_dropped() { printf 'jobs: {}\n' > "$1/$WORKFLOW"; }
plant_library_pass_dropped() {
  grep -v -- '--all-features' "$1/$WORKFLOW" > "$1/w.new"; mv "$1/w.new" "$1/$WORKFLOW"
}
plant_one_width() {
  grep -vF '"f32::fn3"' "$1/clippy.toml" > "$1/c.new"; mv "$1/c.new" "$1/clippy.toml"
}
plant_libm_trig_dropped() {
  grep -vF '"libm::sin"' "$1/clippy.toml" > "$1/c.new"; mv "$1/c.new" "$1/clippy.toml"
}
plant_below_floor() {
  grep -vF 'fn7"' "$1/clippy.toml" > "$1/c.new"; mv "$1/c.new" "$1/clippy.toml"
}
plant_viewer_census_dropped() {
  grep -v -- '--features app --lib' "$1/$WORKFLOW" > "$1/w.new"; mv "$1/w.new" "$1/$WORKFLOW"
}
plant_browser_census_dropped() {
  grep -v -- '--target wasm32' "$1/$WORKFLOW" > "$1/w.new"; mv "$1/w.new" "$1/$WORKFLOW"
}
plant_backend_census_dropped() {
  printf '          cargo clippy --all-targets -- -D warnings\n' > "$1/$INTERVAL_WORKFLOW"
}
plant_backend_census_unread() {
  grep -v -- 'python3' "$1/$INTERVAL_WORKFLOW" > "$1/w.new"; mv "$1/w.new" "$1/$INTERVAL_WORKFLOW"
}
plant_misnamed_package() {
  printf '[package]\nname = "other"\n' > "$1/crates/clean/Cargo.toml"
}

gate_selftest() {
  local want="the census of system-libm calls is not wired"
  gate_selftest_clean
  gate_selftest_case "$want" plant_census_dropped
  gate_selftest_case "$want" plant_library_pass_dropped
  gate_selftest_case "$want" plant_one_width
  gate_selftest_case "$want" plant_libm_trig_dropped
  gate_selftest_case "$want" plant_below_floor
  gate_selftest_case "$want" plant_viewer_census_dropped
  gate_selftest_case "$want" plant_browser_census_dropped
  gate_selftest_case "$want" plant_backend_census_dropped
  gate_selftest_case "$want" plant_backend_census_unread
  gate_selftest_case "$want" plant_misnamed_package
  python3 "$GATE_REPO_ROOT/$CENSUS" --selftest
  printf '%s selftest OK: passes a clean fixture; fires on a missing census step, a missing library pass, a function at one width, a Real trig without its libm entry, a list below the floor, a missing census of the viewer (natively and at wasm32) or of interval-transcendentals, a pass there that no census reads, and a package not named as its directory; the census passed its own\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
