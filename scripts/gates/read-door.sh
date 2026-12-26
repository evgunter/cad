#!/usr/bin/env bash
# read-door.sh — no decision of a box value is taken past the read door.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE it serves (ERROR-DESIGN E12): over a box a value is its
# expression, and a margin's sign is read on the intersection of the
# value's enclosure and the certified enclosures of its expression over
# the box's brackets (`crates/geom-core/src/sym/read.rs`). A decision at
# `Sym<T>` is `Decide::sign_within`, or `Decide::hull_bound_within` or
# `Decide::zero_as_read_within`, whose
# one body is `Sym::decide_sign`: it reads the value's own sign, the
# identity test, and then the door (a bound in its own order:
# `Decide::hull_bound_within`).
#
# WHAT IT COMPARES THE TREE AGAINST (`scripts/gates/README.md`, "What a
# census compares the tree against"): no copy of the tree. Each hazard
# site carries its decision where it is written.
#
#  1. A SIGN READ INSIDE THE TIER. Every production `sign_within` or
#     `hull_bound_within` or `zero_as_read_within` in geom-core's `sym.rs` and `sym/` (a call, a
#     method path, any token but a definition; `#[cfg(test)]` code and the test-only modules a
#     `#[cfg(test)] #[path = ...]` includes are not production) carries
#     `// read-door: <class> — <why>` on its line or on the comment lines
#     just above it. The classes: `value` (the value's own reading, asked
#     first: exactly one site, and it reads `self.own_number()`) and
#     `door` (the door's reading of an intersection). An unmarked site,
#     an unknown class, a marker with no site under it, a second `value`
#     site and a `value` site that reads anything but the value's own
#     number are red; and `decide_sign` asks the door (`read::read(`)
#     once. A file a `#[cfg(test)] #[path]` includes is not production
#     unless a production `mod` or `#[path]` names it too.
#  2. THE VALUE CHANNEL OUT. `clippy.toml`'s `disallowed-methods` names
#     `geom_core::Sym::value` (the lane scalar a `Sym` carries: at
#     `Sym<Interval>` the value's interval without its expression), and
#     every library root denies the lint, so each production use carries
#     `#[expect(clippy::disallowed_methods, reason = "<class>: <why>")]`,
#     which clippy resolves through renames and reds once it is stale.
#     The classes: `handoff` (handed on to a consumer, no sign read),
#     `proposal` (an f64 proposal a check at the lane admits), `sign` (a
#     sign read past the door, each on a row), `exact zero` (`[0, 0]`, a
#     definite answer the door never re-asks), `content key` and `bit
#     identity` (the value's bits, no sign). This gate holds that the
#     door is listed and runs the class check's selftest; the check
#     itself (`scripts/read_door_value_classes.py`) reads clippy's forced
#     report of the library passes in ci.yml's clippy step and holds that
#     the reason over each use starts with a known class.
#  3. THE ENDS READ WITHOUT ASKING. `clippy.toml` names
#     `geom_core::SpanLocate::unasked_ends` the same way: the ends of a
#     value that may not certify. Its classes are listed there, and the
#     same class check holds them.
#
# WHAT IT DOES NOT SEE:
#  - a comparison on the scalar's own number inside `sym/`, e.g.
#    an end of `m.own_number().ends()` or a `certified_bracket()` of it
#    compared: `Sym::own_number` is visible to the tier alone, which
#    computes every operation on the number and reads it for every trait
#    it implements (`Bounds`, `SpanLocate`, `Real`), so a sign taken by
#    hand there is a read no token marks. The module is the scalar's
#    own; a reviewer reads it;
#  - a second use of the value channel inside an item already under its
#    `#[expect]`: clippy reds an expect only when it is unfulfilled, so
#    the second use is silent, and the class check reads the first's
#    class for it;
#  - what a `door` site reads: the class is asserted at the site, and
#    only `value` is held to what it reads;
#  - a bracket read through `Bounds::ends`/`certified_bracket` (or
#    `Decide::enclosure_probe`) of a generic `T` that is a `Sym<Interval>`
#    at run time, compared by hand: the wider census of raw bracket reads,
#    measured on `work/boxfinish/nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door.md`
#    and not built here;
#  - `demos/`, `benches/` and `tools/`, roots outside the workspace.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

SYM=crates/geom-core/src/sym.rs
SYM_DIR=crates/geom-core/src/sym
CLASSES="value door"
# The value channel's class check, wherever the gate's root is.
CLASS_CHECK="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/read_door_value_classes.py"

# The production sources of the tier: `sym.rs` and every file under
# `sym/` but those a `#[cfg(test)] #[path = "..."]` includes.
tier_files() {
  local tests; local -a marks
  # Armed by `#[cfg(test)]`, through the attributes that follow it (one
  # may span lines), to the item they sit on.
  # Each `#[path]` (and each plain `mod name;`) prints as `T name` under
  # `#[cfg(test)]` and `P name` elsewhere; a file is left out only where
  # a test names it and no production declaration does.
  tests=$(cat "$SYM" "$SYM_DIR"/*.rs 2>/dev/null | awk '
    /^[[:space:]]*#\[cfg\(test\)\]/ { armed = 1; next }
    match($0, /#\[path = "[^"]+"\]/) {
      p = substr($0, RSTART + 10, RLENGTH - 12); sub(/^sym\//, "", p)
      print (armed ? "T " : "P ") p; if (armed) next
    }
    !armed && match($0, /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?mod[[:space:]]+[a-z_0-9]+;/) {
      m = $0; sub(/^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?mod[[:space:]]+/, "", m); sub(/;.*/, "", m)
      print "P " m ".rs"
    }
    armed && /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?(mod|fn|impl|use|struct|enum|const|static)[[:space:]]/ { armed = 0 }')
  mapfile -t marks <<< "$tests"
  { printf '%s\n' "$SYM"; find "$SYM_DIR" -name '*.rs' -type f; } | sort | while read -r f; do
    local b; b=$(basename "$f")
    if gate_contains "T $b" "${marks[@]}" && ! gate_contains "P $b" "${marks[@]}"; then
      continue
    fi
    printf '%s\n' "$f"
  done
}

gate() {
  local f
  for f in clippy.toml "$SYM"; do gate_require_file "$f"; done
  local bad=0
  local door
  for door in geom_core::Sym::value geom_core::SpanLocate::unasked_ends; do
    if ! grep -qF "path = \"$door\"" clippy.toml; then
      printf 'clippy.toml: disallowed-methods does not name %s\n' "$door"
      bad=1
    fi
  done
  local files
  mapfile -t files < <(tier_files)
  GATE_SCAN_FILES=${#files[@]}
  local sites
  sites=$(gate_rust_code --skip-cfg-test "${files[@]}" \
    | grep -E '\b(sign|hull_bound|zero_as_read)_within\b' | grep -vE '\bfn[[:space:]]+(sign|hull_bound|zero_as_read)_within\b' \
    | sed -E 's/^([^:]+:[0-9]+):.*/\1/' || true)
  local verdicts
  verdicts=$(printf '%s\n' "$sites" | python3 -c '
import re, sys
classes = sys.argv[1].split()
sites = {}
for s in sys.stdin.read().split():
    f, n = s.rsplit(":", 1)
    sites.setdefault(f, set()).add(int(n))
MARK = re.compile(r"//\s*read-door:\s*(\S+)\s*—\s*\S")
value = {}
for f in sys.argv[2:]:
    lines = open(f, encoding="utf-8").read().split("\n")
    marked = set()
    for i, line in enumerate(lines, 1):
        m = MARK.search(line)
        if not m:
            continue
        if m.group(1) not in classes:
            print(f"{f}:{i}: unknown class `{m.group(1)}` (known: {sys.argv[1]})")
        # The site under a marker: its own line, or the first line below
        # the run of comment lines it starts.
        j = i
        while j < len(lines) and lines[j - 1].lstrip().startswith("//") and j not in sites.get(f, set()):
            j += 1
        if j in sites.get(f, set()):
            marked.add(j)
            if m.group(1) == "value":
                value.setdefault(f, set()).add(j)
        else:
            print(f"{f}:{i}: a read-door marker with no sign read under it")
    for n in sorted(sites.get(f, set()) - marked):
        print(f"{f}:{n}: a sign read in the symbolic tier with no `// read-door: <class> — <why>`: {lines[n - 1].strip()}")
    for n in sorted(value.get(f, set())):
        if "self.own_number().sign_within(" not in lines[n - 1]:
            print(f"{f}:{n}: a `value` site that reads something other than the own number of the value: {lines[n - 1].strip()}")
total = sum(len(v) for v in value.values())
if total != 1:
    print(f"the tier holds {total} `value` sites, not one (the reading of the value itself, asked first)")
' "$CLASSES" "${files[@]}")
  if [ -n "$verdicts" ]; then
    printf '%s\n' "$verdicts"
    bad=1
  fi
  local asks
  asks=$(gate_rust_code --skip-cfg-test "$SYM" | grep -cF 'read::read(' || true)
  if [ "$asks" != 1 ]; then
    printf '%s: decide_sign asks the read door %s time(s), not once\n' "$SYM" "$asks"
    bad=1
  fi
  if ! python3 "$CLASS_CHECK" --selftest >/dev/null; then
    printf 'scripts/read_door_value_classes.py: its selftest fails\n'
    bad=1
  fi
  if [ "$bad" -ne 0 ]; then
    gate_error "a decision of a box value is not held to the read door (above): a sign over a box is read in Sym::decide_sign and the door (crates/geom-core/src/sym/read.rs), each site marked with its class, and the value channel and the blind read of a value's ends (SpanLocate::unasked_ends) are listed in clippy.toml"
    exit 1
  fi
  gate_ok "the read door holds: every sign read in the tier carries its class, decide_sign asks the door once, and the value channel and the blind read of ends are listed doors"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/$SYM_DIR"
  printf 'disallowed-methods = [\n    { path = "geom_core::Sym::value", reason = "r" },\n    { path = "geom_core::SpanLocate::unasked_ends", reason = "r" },\n]\n' > "$1/clippy.toml"
  cat > "$1/$SYM" <<'EOF'
impl<T: Decide> Sym<T> {
    fn decide_sign(self, band: Band) -> Result<Decided, Indeterminate> {
        // read-door: value — the value's own reading
        let numeric = self.own_number().sign_within(band);
        if let Some(read) = read::read(self.node(), over, band) {
            return read;
        }
        numeric
    }
}
#[cfg(test)]
#[path = "sym/probe.rs"]
mod probe;
#[cfg(test)]
mod tests {
    fn t() { let _ = m.sign_within(band()); }
}
EOF
  cat > "$1/$SYM_DIR/read.rs" <<'EOF'
fn read_in() {
    // read-door: door — the intersection's reading
    // over two lines of comment
    if let Ok(decided) = x.sign_within(band) {
        return decided;
    }
}
EOF
  printf 'fn t() { let _ = m.sign_within(band()); }\n' > "$1/$SYM_DIR/probe.rs"
}

plant_new_sign_read() {
  printf 'fn elsewhere() { let s = self.own_number().sign_within(band); }\n' > "$1/$SYM_DIR/point.rs"
}

plant_new_bound_read() {
  printf 'fn elsewhere() { let s = self.own_number().hull_bound_within(band); }\n' > "$1/$SYM_DIR/point.rs"
}

plant_a_path_read() {
  printf 'fn elsewhere() { let f = <T as Decide>::sign_within; f(m, band) }\n' > "$1/$SYM_DIR/point.rs"
}

plant_unknown_class() {
  sed -i 's/read-door: door/read-door: hunch/' "$1/$SYM_DIR/read.rs"
}

plant_orphan_marker() {
  printf '// read-door: door — nothing under it\nfn nothing() {}\n' >> "$1/$SYM_DIR/read.rs"
}

plant_door_unasked() {
  sed -i 's/read::read(/read_elsewhere(/' "$1/$SYM"
}

plant_second_value_site() {
  printf 'fn other() {\n    // read-door: value — claimed, not the value\n    let s = m.sign_within(band);\n}\n' >> "$1/$SYM_DIR/read.rs"
}

plant_a_shared_test_path() {
  printf '#[path = "sym/probe.rs"]\nmod probe_shared;\n' >> "$1/$SYM"
}

plant_door_unlisted() {
  sed -i '/geom_core::Sym::value/d' "$1/clippy.toml"
}

plant_blind_ends_unlisted() {
  sed -i '/unasked_ends/d' "$1/clippy.toml"
}

gate_selftest() {
  local want="a decision of a box value is not held to the read door"
  gate_selftest_clean
  gate_selftest_case "$want" plant_new_sign_read
  gate_selftest_case "$want" plant_new_bound_read
  gate_selftest_case "$want" plant_a_path_read
  gate_selftest_case "$want" plant_unknown_class
  gate_selftest_case "$want" plant_orphan_marker
  gate_selftest_case "$want" plant_door_unasked
  gate_selftest_case "$want" plant_door_unlisted
  gate_selftest_case "$want" plant_blind_ends_unlisted
  gate_selftest_case "$want" plant_second_value_site
  gate_selftest_case "$want" plant_a_shared_test_path
  printf 'read-door selftest OK: passes a clean fixture with a test-only module and a marker over two comment lines; fires on an unmarked sign read, of a value or a bound, a method-path read, an unknown class, a marker with no read under it, a decide_sign that does not ask the door, the value channel or the blind read of ends dropped from clippy.toml, a second `value` site, and a test-only module a production `#[path]` also names\n'
}

gate_parse_args "$@"
gate_main
