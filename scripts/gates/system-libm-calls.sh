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
# WHERE ONLY PLAIN CLIPPY RUNS (the viewer job, and
# `interval-transcendentals`' own job, whose root denies the lint outside
# `cfg(test)`): an `allow` or `expect` of the lint hides a call there.
# So THE SCOPES — every `allow`/`expect` naming `clippy::disallowed_methods`
# in `crates/*/src` and `interval-transcendentals/src`, per file — are
# pinned at `system-libm-scopes.counts`, and a new one, or one gone, is
# red here. What that holds is the count of those spellings, per file,
# and no more. In `interval-transcendentals` a call outside its two
# pinned modules (`trig.rs`, `invtrig.rs`, which pad `libm`'s trig) and
# outside any other scope is a plain clippy error in its job.
#
# WHAT THE PIN CANNOT SEE: a scope spelled another way —
# `#[cfg_attr(not(test), allow(clippy::disallowed_methods))]`, or a group
# that silences the lint, `#[allow(clippy::style)]` or
# `#[allow(clippy::all)]`; and a call added INSIDE a pinned scope (a
# std `exp` or `hypot` in `interval-transcendentals`' `trig.rs`, under
# its pinned `#![expect]`): the count does not move, and that job's
# plain clippy passes. In the lint job's crates the forced census reads
# through every attribute, so the exposure is the viewer on a run whose
# scope excludes it, and `interval-transcendentals`
# (`work/oneround/the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers.md`).
#
# THE SCOPE RULE the census reads (`-p NAME` is `crates/NAME/`): every
# package under `crates/` is named as its directory.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

CENSUS=scripts/system_libm_census.py
WORKFLOW=.github/workflows/ci.yml
SCOPES=scripts/gates/system-libm-scopes.counts
FLOOR=25

gate() {
  local f
  for f in "$CENSUS" "$WORKFLOW" "$SCOPES" clippy.toml; do gate_require_file "$f"; done
  local report
  if ! report=$(python3 - "$WORKFLOW" "$SCOPES" "$CENSUS" "$FLOOR" <<'PY'
import collections, glob, os, re, sys

workflow, scopes_path, census, floor = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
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

flow = open(workflow).read()
for need in ("--lib --bins --message-format=json -- --force-warn clippy::disallowed_methods",
             "--lib --bins --examples --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods",
             f'python3 {census} --check --scope "$SCOPE"'):
    if need not in flow:
        bad.append(f"{workflow}: the lint job does not run `{need}`")

def attrs(text):
    for m in re.finditer(r"#!?\[\s*(?:allow|expect)\s*\(", text):
        depth, i = 1, m.end()
        while i < len(text) and depth:
            depth += {"(": 1, ")": -1}.get(text[i], 0)
            i += 1
        yield text[m.end():i]
found = collections.Counter()
files = glob.glob("crates/*/src/**/*.rs", recursive=True) + glob.glob("interval-transcendentals/src/**/*.rs", recursive=True)
for p in sorted(files):
    t = open(p, encoding="utf-8").read()
    for body in attrs(t):
        if "clippy::disallowed_methods" in body:
            found[p] += 1
pinned = {}
for line in open(scopes_path):
    line = line.strip()
    if line and not line.startswith("#"):
        path, n = line.rsplit(" ", 1)
        pinned[path] = int(n)
for p in sorted(set(found) | set(pinned)):
    if found[p] != pinned.get(p, 0):
        bad.append(f"{p}: {found[p]} allow/expect scope(s) of clippy::disallowed_methods, pinned at {pinned.get(p, 0)}")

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
    gate_error "the census of system-libm calls is not wired, or an allow/expect scope of its lint moved (above): clippy reports the calls under clippy.toml's list, the lint job's library-only passes feed $CENSUS, and $SCOPES pins every scope that hides a call from plain clippy"
    exit 1
  fi
  gate_ok "the census of system-libm calls is wired: clippy.toml's list at both widths with libm's trig for Real's, the two library-only passes and the census step in the lint job, every allow/expect scope of the lint at its pin, and every package named as its directory"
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
  {
    printf '          cargo clippy $SCOPE --lib --bins --message-format=json -- --force-warn clippy::disallowed_methods > "$LIBRARIES"\n'
    printf '          cargo clippy $SCOPE --lib --bins --examples --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods >> "$LIBRARIES"\n'
    printf '          python3 %s --check --scope "$SCOPE" --tests "$DIAGNOSTICS" < "$LIBRARIES" || status=1\n' "$CENSUS"
  } > "$1/$WORKFLOW"
  printf '#[allow(clippy::disallowed_methods, reason = "r")]\nfn f() {}\n' >> "$1/crates/clean/src/lib.rs"
  printf '# pins\ncrates/clean/src/lib.rs 1\n' > "$1/$SCOPES"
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
plant_new_allow() {
  printf '#[expect(\n    clippy::disallowed_methods,\n    reason = "hides a call from plain clippy"\n)]\nfn g() {}\n' >> "$1/crates/clean/src/lib.rs"
}
plant_allow_in_interval() {
  mkdir -p "$1/interval-transcendentals/src"
  printf '#![allow(clippy::disallowed_methods)]\n' > "$1/interval-transcendentals/src/lib.rs"
}
plant_scope_gone() {
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/clean/src/lib.rs"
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
  gate_selftest_case "$want" plant_new_allow
  gate_selftest_case "$want" plant_allow_in_interval
  gate_selftest_case "$want" plant_scope_gone
  gate_selftest_case "$want" plant_misnamed_package
  python3 "$GATE_REPO_ROOT/$CENSUS" --selftest
  printf '%s selftest OK: passes a clean fixture; fires on a missing census step, a missing library pass, a function at one width, a Real trig without its libm entry, a list below the floor, a new allow/expect scope (in crates and in interval-transcendentals), a pinned scope gone, and a package not named as its directory; the census passed its own\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
