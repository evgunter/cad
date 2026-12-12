#!/usr/bin/env bash
# read-door.sh — no decision of a box value is taken past the read door.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE it serves (ERROR-DESIGN E12): over a box a value is its
# expression, and a margin's sign is read on the intersection of the
# value's enclosure and the certified enclosures of its expression over
# the box's brackets (`crates/geom-core/src/sym/read.rs`). A decision at
# `Sym<T>` is `Decide::sign_within`, whose body is `Sym::decide_sign`: it
# reads the value's own sign, the identity test, and then the door.
#
# WHAT THIS GATE HOLDS, two halves:
#
#  1. THE DOOR'S OWN SITES. In geom-core's `sym.rs` and `sym/`, the
#     production calls of a `sign_within` (a definition excluded) are
#     exactly `DOOR_SITES`: the value's own reading in `decide_sign`, and
#     the door's two readings of its intersection in `read.rs`; and
#     `decide_sign` asks the door once (`read::read(`). A new call reads
#     a sign inside the symbolic tier past the door and is red, as is a
#     listed one that has gone.
#  2. THE VALUE CHANNEL OUT, counted by clippy and not by this script.
#     `clippy.toml`'s `disallowed-methods` names `geom_core::Sym::value`
#     (the lane scalar a `Sym` carries: at `Sym<Interval>` the value's
#     interval without its expression), the lint job's clippy runs with
#     `--force-warn clippy::disallowed_methods`, and
#     `scripts/read_door_census.py` holds the production uses per file at
#     `scripts/gates/read-door-value-reads.counts`. Every library root
#     already denies the lint outside tests, so a production use carries
#     an `#[expect(clippy::disallowed_methods, reason = ...)]` saying
#     why it decides no margin. This gate holds the wiring: the door in
#     `clippy.toml`, the census step in the lint job, the pins file.
#
# WHAT IT DOES NOT SEE:
#  - a bracket read through `Bounds::lo`/`hi`/`certified_bracket` (or
#    `Decide::enclosure_probe`) of a generic `T` that is a `Sym<Interval>`
#    at run time, compared by hand: the wider census of raw bracket reads,
#    measured on `work/boxfinish/nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door.md`
#    and not built here;
#  - the value channel read inside geom-core's `sym` module through
#    `Sym::own_number`, visible to that module alone, rather than the
#    method (the module is the scalar's own and computes every operation
#    on it);
#  - `demos/`, `benches/` and `tools/`, roots outside the workspace.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

PINS=scripts/gates/read-door-value-reads.counts
CENSUS=scripts/read_door_census.py
WORKFLOW=.github/workflows/ci.yml
SYM=crates/geom-core/src/sym.rs
DOOR=crates/geom-core/src/sym/read.rs
# `file<TAB>statement` of every production `sign_within` call in the tier.
DOOR_SITES=$(printf '%s\t%s\n' \
  "$SYM" 'let numeric = self.own_number().sign_within(band);' \
  "$DOOR" 'if let Ok(decided) = x.sign_within(band) {' \
  "$DOOR" 'answer = at.map(|x| (Method::Declined, x.sign_within(band)));')

gate() {
  local f
  for f in "$PINS" "$CENSUS" "$WORKFLOW" clippy.toml "$SYM" "$DOOR"; do gate_require_file "$f"; done
  local bad=0
  if ! grep -qF 'path = "geom_core::Sym::value"' clippy.toml; then
    printf 'clippy.toml: disallowed-methods does not name geom_core::Sym::value\n'
    bad=1
  fi
  if ! grep -qF "python3 $CENSUS --check" "$WORKFLOW"; then
    printf '%s: the lint job does not pipe its clippy diagnostics to %s --check\n' "$WORKFLOW" "$CENSUS"
    bad=1
  fi
  if grep -vE '^(#.*|crates/[^ ]+\.rs [1-9][0-9]*)$' "$PINS" | grep -q .; then
    printf '%s: a line that is neither a comment nor "<file> <count>"\n' "$PINS"
    bad=1
  fi
  local files=("$SYM")
  mapfile -t -O 1 files < <(find crates/geom-core/src/sym -name '*.rs' -type f | sort)
  GATE_SCAN_FILES=${#files[@]}
  local found want
  found=$(gate_rust_code --skip-cfg-test "${files[@]}" \
    | grep -E 'sign_within\(' | grep -vE '\bfn[[:space:]]+sign_within\b' \
    | sed -E 's/^([^:]+):[0-9]+:[[:space:]]*/\1\t/; s/[[:space:]]+$//' | sort || true)
  want=$(printf '%s\n' "$DOOR_SITES" | sort)
  if [ "$found" != "$want" ]; then
    printf 'a sign read in the symbolic tier that is not one of the door'"'"'s own sites:\n'
    diff <(printf '%s\n' "$want") <(printf '%s\n' "$found") | sed -n 's/^[<>] /  /p' || true
    bad=1
  fi
  local asks
  asks=$(gate_rust_code --skip-cfg-test "$SYM" | grep -cF 'read::read(' || true)
  if [ "$asks" != 1 ]; then
    printf '%s: decide_sign asks the read door %s time(s), not once\n' "$SYM" "$asks"
    bad=1
  fi
  if [ "$bad" -ne 0 ]; then
    gate_error "a decision of a box value is not held to the read door (above): a sign over a box is read in Sym::decide_sign and the door (crates/geom-core/src/sym/read.rs), and the value channel's production uses are counted by $CENSUS at $PINS"
    exit 1
  fi
  gate_ok "the read door holds: the tier's sign reads are the door's own, decide_sign asks it once, and the value channel's census is wired"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom-core/src/sym" "$1/scripts/gates" "$1/.github/workflows"
  printf 'disallowed-methods = [\n    { path = "geom_core::Sym::value", reason = "r" },\n]\n' > "$1/clippy.toml"
  printf '          python3 %s --check < "$DIAGNOSTICS" || status=1\n' "$CENSUS" > "$1/$WORKFLOW"
  printf '# pins\ncrates/editor-core/src/eval/mod.rs 1\n' > "$1/$PINS"
  printf '# census\n' > "$1/$CENSUS"
  cat > "$1/$SYM" <<'EOF'
impl<T: Decide> Sym<T> {
    fn decide_sign(self, band: Band) -> Result<Decided, Indeterminate> {
        let numeric = self.own_number().sign_within(band);
        if let Some(read) = read::read(self.node(), over, band, climbed) {
            return read;
        }
        numeric
    }
}
#[cfg(test)]
mod tests {
    fn t() { let _ = m.sign_within(band()); }
}
EOF
  cat > "$1/$DOOR" <<'EOF'
fn read_in() {
    for method in methods {
        if let Ok(decided) = x.sign_within(band) {
            break;
        }
    }
    answer = at.map(|x| (Method::Declined, x.sign_within(band)));
}
EOF
}

plant_new_sign_read() {
  printf 'fn elsewhere() { let s = self.own_number().sign_within(band); }\n' > "$1/crates/geom-core/src/sym/point.rs"
}

plant_door_site_gone() {
  sed -i '/Method::Declined/d' "$1/$DOOR"
}

plant_door_unasked() {
  sed -i 's/read::read(/read_elsewhere(/' "$1/$SYM"
}

plant_census_unwired() {
  printf '\n' > "$1/$WORKFLOW"
}

plant_door_unlisted() {
  printf 'disallowed-methods = []\n' > "$1/clippy.toml"
}

plant_pin_malformed() {
  printf 'crates/editor-core/src/eval/mod.rs one\n' >> "$1/$PINS"
}

gate_selftest() {
  local want="a decision of a box value is not held to the read door"
  gate_selftest_clean
  gate_selftest_case "$want" plant_new_sign_read
  gate_selftest_case "$want" plant_door_site_gone
  gate_selftest_case "$want" plant_door_unasked
  gate_selftest_case "$want" plant_census_unwired
  gate_selftest_case "$want" plant_door_unlisted
  gate_selftest_case "$want" plant_pin_malformed
  python3 "$GATE_REPO_ROOT/$CENSUS" --selftest
}

gate_parse_args "$@"
gate_main
