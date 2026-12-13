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
# WHAT IT COMPARES THE TREE AGAINST (`scripts/gates/README.md`, "What a
# census compares the tree against"): no copy of the tree. Each hazard
# site carries its decision where it is written.
#
#  1. A SIGN READ INSIDE THE TIER. Every production `sign_within` in
#     geom-core's `sym.rs` and `sym/` (a call, a method path, any token
#     but a definition; `#[cfg(test)]` code and the test-only modules a
#     `#[cfg(test)] #[path = ...]` includes are not production) carries
#     `// read-door: <class> — <why>` on its line or on the comment lines
#     just above it. The classes: `value` (the value's own reading, asked
#     first) and `door` (the door's reading of an intersection). An
#     unmarked site, an unknown class and a marker with no site under it
#     are red; and `decide_sign` asks the door (`read::read(`) once.
#  2. THE VALUE CHANNEL OUT. `clippy.toml`'s `disallowed-methods` names
#     `geom_core::Sym::value` (the lane scalar a `Sym` carries: at
#     `Sym<Interval>` the value's interval without its expression), and
#     every library root denies the lint, so each production use carries
#     `#[expect(clippy::disallowed_methods, reason = "<class>: <why>")]`,
#     which clippy resolves through renames and reds once it is stale.
#     This gate holds that the door is listed.
#
# WHAT IT DOES NOT SEE:
#  - a comparison on the scalar's own number inside `sym/`, e.g.
#    `Bounds::lo(m.own_number()) > 0.0`: `Sym::own_number` is visible to
#    the tier alone, which computes every operation on the number and
#    reads it for every trait it implements (`Bounds`, `SpanLocate`,
#    `Real`), so a sign taken by hand there is a read no token marks.
#    The module is the scalar's own; a reviewer reads it;
#  - a bracket read through `Bounds::lo`/`hi`/`certified_bracket` (or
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

# The production sources of the tier: `sym.rs` and every file under
# `sym/` but those a `#[cfg(test)] #[path = "..."]` includes.
tier_files() {
  local tests
  # Armed by `#[cfg(test)]`, through the attributes that follow it (one
  # may span lines), to the item they sit on.
  tests=$(cat "$SYM" "$SYM_DIR"/*.rs 2>/dev/null | awk '
    /^[[:space:]]*#\[cfg\(test\)\]/ { armed = 1; next }
    armed && match($0, /#\[path = "[^"]+"\]/) {
      p = substr($0, RSTART + 10, RLENGTH - 12); sub(/^sym\//, "", p); print p; next
    }
    armed && /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?(mod|fn|impl|use|struct|enum|const|static)[[:space:]]/ { armed = 0 }')
  { printf '%s\n' "$SYM"; find "$SYM_DIR" -name '*.rs' -type f; } | sort | while read -r f; do
    if ! printf '%s\n' "$tests" | grep -qxF "$(basename "$f")"; then printf '%s\n' "$f"; fi
  done
}

gate() {
  local f
  for f in clippy.toml "$SYM"; do gate_require_file "$f"; done
  local bad=0
  if ! grep -qF 'path = "geom_core::Sym::value"' clippy.toml; then
    printf 'clippy.toml: disallowed-methods does not name geom_core::Sym::value\n'
    bad=1
  fi
  local files
  mapfile -t files < <(tier_files)
  GATE_SCAN_FILES=${#files[@]}
  local sites
  sites=$(gate_rust_code --skip-cfg-test "${files[@]}" \
    | grep -E '\bsign_within\b' | grep -vE '\bfn[[:space:]]+sign_within\b' \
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
        else:
            print(f"{f}:{i}: a read-door marker with no sign read under it")
    for n in sorted(sites.get(f, set()) - marked):
        print(f"{f}:{n}: a sign read in the symbolic tier with no `// read-door: <class> — <why>`: {lines[n - 1].strip()}")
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
  if [ "$bad" -ne 0 ]; then
    gate_error "a decision of a box value is not held to the read door (above): a sign over a box is read in Sym::decide_sign and the door (crates/geom-core/src/sym/read.rs), each site marked with its class, and the value channel is listed in clippy.toml"
    exit 1
  fi
  gate_ok "the read door holds: every sign read in the tier carries its class, decide_sign asks the door once, and the value channel is a listed door"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/$SYM_DIR"
  printf 'disallowed-methods = [\n    { path = "geom_core::Sym::value", reason = "r" },\n]\n' > "$1/clippy.toml"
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

plant_door_unlisted() {
  printf 'disallowed-methods = []\n' > "$1/clippy.toml"
}

gate_selftest() {
  local want="a decision of a box value is not held to the read door"
  gate_selftest_clean
  gate_selftest_case "$want" plant_new_sign_read
  gate_selftest_case "$want" plant_a_path_read
  gate_selftest_case "$want" plant_unknown_class
  gate_selftest_case "$want" plant_orphan_marker
  gate_selftest_case "$want" plant_door_unasked
  gate_selftest_case "$want" plant_door_unlisted
  printf 'read-door selftest OK: passes a clean fixture with a test-only module and a marker over two comment lines; fires on an unmarked sign read, a method-path read, an unknown class, a marker with no read under it, a decide_sign that does not ask the door, and the value channel dropped from clippy.toml\n'
}

gate_parse_args "$@"
gate_main
