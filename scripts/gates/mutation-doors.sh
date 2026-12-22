#!/usr/bin/env bash
# mutation-doors.sh — every public mutation door into a `topo::Body`
# carries its pcurve-staleness posture at its site,
# `// pcurve-posture: POSTURE — NOTE`, and keeps D1's tier-1
# postcondition or says at its site why tier 1 survives it,
# `// tier1: survives — WHY`. ONE home; ci.yml's `lint` job runs every
# gate in this directory.
#
# THE RULE (`docs/DESIGN.md`, `[one-way.places]`; the postures are
# defined in `crates/topo/src/pcurves/staleness_posture.rs`'s module
# docs). Each door keeps a stored pcurve row current or drops it, and
# the finish completes the rest. Which of the four postures a door holds
# (`Maintains`, `Transfers`, `Neither`, `Completes`) is written on the
# `fn`'s own line or above it in the same item (below its attributes),
# read by `site_markers.py`; the NOTE says only what is particular to
# this door, since the reason a posture is safe is stated once with the
# postures (the census rule, `scripts/gates/README.md`).
#
# THE DOORS are `mutation_doors.py`'s walk of `topo/src` (its header
# says what it admits and what it cannot see), and the crate's own
# ring-promotion doors, which that walk does not reach: every `fn` of
# `euler_kill.rs` whose code calls `.mfkrh_with(` or
# `.mfkrh_piece_with(`, bar the shared helper `mfkrh_piece_with`.
#
# THE REDS:
#  - a door with no marker, a marker whose class is no posture or that
#    has no note, and a marker no door is under (stale);
#  - a door whose own body calls the minting pass (`mint_pcurves` or
#    `mint_pcurves_of`) and whose marker says anything but `Maintains`:
#    the pass clears what it re-derives, so a door that closes with it
#    replaces a stale row rather than refusing it. Only the pass and a
#    fixture builder are `Maintains` by a call;
#  - OVER-STRIPPING, which is otherwise silent: the pass's test-support
#    spellings and the two fixture builders (`mint_pcurves`,
#    `mint_pcurves_of`, `cyl_wall_sheet`, `set_sheet_sense`) must each
#    still read as calling the pass, the public `mfkrh`,
#    `mfkrh_minting` and `mfkrh_plug` must still read as entering the
#    ring promotion, and the walk must find at least DOORS_MEASURED − 2
#    doors. A lexing gap that erased a needle everywhere would leave
#    every other check green over a surface it had stopped reading.
#
# THE TIER-1 POSTCONDITION (`docs/DESIGN.md` D1, Ev's per-door sweep
# ruling, `work/perf/d1-per-op-tier1-sweep-price`, PR 2305). A door
# either ends with the per-operator assertion (its body names
# `assert_euler_postcondition`), or opens a surgery scope
# (`begin_surgery` / `enter_surgery`) and closes it, which is the same
# claim made once over the door's whole sequence — with the tier-1 sweep
# (`sweep_and_close`, `close_gated`, `leave_surgery_and_sweep`), or
# without it (`close_already_checked`, `leave_surgery`) where its own
# body debug-asserts a whole-body check (`debug_assert` beside
# `validate_closed`, `validate_geometric` or `validate`; a typed
# `validate_closed(..).map_err(..)` gate is not that claim: it answers a
# kernel bug with an error return where the operators used to panic).
# Any other door carries `// tier1: survives — WHY` at its `fn`, WHY
# being why tier 1 survives it; if it does not, that is a finding, not a
# marker. THE REDS: a door that opens a scope and closes nothing (it
# silences D1's tier-1 postcondition for every operator run on that body
# afterwards, and nothing at runtime says so); a non-sweeping close with
# no whole-body debug assertion; a door that does none of these and
# carries no tier1 marker; a tier1 marker on a door that asserts or
# scopes, or on no door (stale). And two pins against over-stripping:
# `mev` must still read as asserting, and `merge_coplanar_faces_staged`
# (the scope the merge doors compose, one call below the walk) as
# opening and closing one with `close_gated`. A scope opened through
# the RAII guard cannot be left open at all; what this adds is the
# guardless pair, lexically, for the doors the walk sees (two opens
# against one close, or a close on one path only, read as closed).
#
# WHAT IT DOES NOT CHECK: that a marker is TRUE. A drop reached through
# a delegate, and an Euler operator's site mint, are invisible to a
# source read, so every marker is taken at its word, with the marker in
# the diff for review. A door that leaves a stale row reads loud at the
# finish, which keeps every row it reaches and certifies it there.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MARKERS="$HERE/site_markers.py"
# The doors the walk finds on the tree this is committed with. The floor
# is this less two; re-measure it when doors are deleted.
DOORS_MEASURED=77

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.door-sites lines=$GATE_VIEW_FILE.door-lines files=$GATE_VIEW_FILE.door-files
  local tier1=$GATE_VIEW_FILE.tier1-sites
  local report status=0
  report=$(python3 -I - "$HERE" "$PWD" "$sites" "$lines" "$files" "$DOORS_MEASURED" "$tier1" <<'PY'
import glob, os, re, sys
sys.path.insert(0, sys.argv[1])
import mutation_doors, rust_strip
root, sites_path, lines_path, files_path, measured, tier1_path = sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], int(sys.argv[6]), sys.argv[7]
try:
    doors = mutation_doors.doors(root)
except mutation_doors.Refused as e:
    print(f"REFUSED {e}")
    sys.exit(0)
if len(doors) + 2 < measured:
    print(f"FLOOR the walk found {len(doors)} door(s) against {measured} measured")
by_name = {}
for rel, line, name, reached in doors:
    by_name[name] = reached
for name in ("mint_pcurves", "mint_pcurves_of", "cyl_wall_sheet", "set_sheet_sense"):
    if not ({"mint_pcurves", "mint_pcurves_of"} & set(by_name.get(name, []))):
        print(f"PIN `{name}` no longer reads as calling the minting pass")
# The ring-promotion doors of euler_kill.rs.
kill = os.path.join(root, "crates/topo/src/euler_kill.rs")
ring = []
if os.path.exists(kill):
    current, at = None, None
    for n, raw in enumerate(rust_strip.blank(open(kill, encoding="utf-8").read()).split("\n"), 1):
        code = raw.lstrip()
        m = re.match(r"(?:pub\(crate\) )?fn ([A-Za-z0-9_]+)", code)
        if m:
            current, at = m.group(1), n
        if current and (".mfkrh_with(" in code or ".mfkrh_piece_with(" in code) and (current, at) not in ring:
            ring.append((current, at))
entering = {name for name, _ in ring}
for name in ("mfkrh", "mfkrh_minting", "mfkrh_plug"):
    if name not in entering:
        print(f"PIN `{name}` no longer reads as entering the ring promotion")
# The tier-1 postcondition, per door.
def line_text(rel, line):
    return open(os.path.join(root, rel), encoding="utf-8").read().split("\n")[line - 1].replace(chr(9), " ")
asserting = []
with open(tier1_path, "w", encoding="utf-8") as fh:
    for rel, line, name, reached in doors:
        r = set(reached)
        if not ({"begin_surgery", "enter_surgery"} & r):
            if "assert_euler_postcondition" in r:
                asserting.append(name)
            else:
                fh.write(f"{rel}\t{line}\t{name}\t1\t{name}\t{line_text(rel, line)}\n")
        elif {"sweep_and_close", "close_gated", "leave_surgery_and_sweep"} & r:
            pass
        elif {"close_already_checked", "leave_surgery"} & r:
            if not ("debug_assert" in r and {"validate_closed", "validate_geometric", "validate"} & r):
                print(f"UNBACKED {rel}::{name}")
        else:
            print(f"LEFTOPEN {rel}::{name}")
if "mev" not in asserting:
    print("PIN `mev` no longer reads as declaring the tier-1 postcondition")
merge = os.path.join(root, "crates/topo/src/merge_faces.rs")
staged = []
if os.path.exists(merge):
    code = rust_strip.blank(open(merge, encoding="utf-8").read())
    staged = [f for f in mutation_doors.fns(code, merge) if f["name"] == "merge_coplanar_faces_staged"]
if not any(mutation_doors.names(f["own"], "begin_surgery") and mutation_doors.names(f["own"], "close_gated") for f in staged):
    print("PIN `merge_coplanar_faces_staged` no longer reads as opening and closing a surgery scope")
seen = {(rel, line) for rel, line, _, _ in doors}
rows = [(rel, line, name, " ".join(reached)) for rel, line, name, reached in doors]
for name, line in ring:
    rel = os.path.relpath(kill, root)
    if name != "mfkrh_piece_with" and (rel, line) not in seen:
        rows.append((rel, line, name, ""))
files = sorted(glob.glob(os.path.join(root, "crates/topo/src/**/*.rs"), recursive=True))
with open(sites_path, "w", encoding="utf-8") as fh:
    for rel, line, name, reached in rows:
        text = open(os.path.join(root, rel), encoding="utf-8").read().split("\n")[line - 1]
        mints = "mints" if {"mint_pcurves", "mint_pcurves_of"} & set(reached.split()) else "-"
        fh.write(f"{rel}\t{line}\t{name}\t1\t{name}\t{mints}\t{text.replace(chr(9), ' ')}\n")
with open(lines_path, "w", encoding="utf-8") as view, open(files_path, "w", encoding="utf-8") as fl:
    for path in files:
        rel = os.path.relpath(path, root)
        fl.write(rel + "\n")
        for n, row in enumerate(rust_strip.blank(open(path, encoding="utf-8").read()).split("\n"), 1):
            if row.strip():
                view.write(f"{rel}:{n}:{row}\n")
print(f"TOTAL {len(rows)}")
PY
  ) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the door walk (mutation_doors.py)" "$status"
  if grep -q '^REFUSED ' <<<"$report"; then
    sed -n 's/^REFUSED //p' <<<"$report"
    gate_error "$(gate_name): the door walk refused (above) — a named fn it cannot read is a door nothing classifies, so this is not a pass; teach mutation_doors.py the construct"
    exit 1
  fi
  local marked
  status=0
  marked=$(python3 -I "$MARKERS" pcurve-posture "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts failed=0
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // pcurve-posture: POSTURE — NOTE)"; next }
    # path, the door, mints, FILE:LINE, CLASS, REASON
    NF >= 5 {
      if ($5 == "-") print "UNMARKED " $4 " (" $2 ")"
      else if ($5 !~ /^(Maintains|Transfers|Neither|Completes)$/) print "CLASS " $4 ": `" $5 "` is not a posture"
      else if ($6 ~ /^[ \t]*$/) print "CLASS " $4 ": " $5 " with no note"
      else if ($3 == "mints" && $5 != "Maintains") print "MINTS " $4 " (" $2 ") declared " $5
    }' | sort -u)
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "public mutation door(s) that declare no pcurve posture (above): write '// pcurve-posture: POSTURE — NOTE' above the fn, below its attributes, with the posture it holds"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a pcurve-posture marker names no posture (Maintains, Transfers, Neither, Completes), has no note, or does not parse (above)"
    failed=1
  fi
  if grep -q '^MINTS ' <<<"$verdicts"; then
    grep '^MINTS ' <<<"$verdicts"
    gate_error "door(s) whose body now calls the minting pass but whose marker says otherwise (above). The pass clears what it re-derives, so a door that closes with it replaces a stale row rather than refusing it: a door keeps each row it touches current or drops it, and the finish completes the rest. Only the pass and a fixture builder are Maintains by a call"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a pcurve-posture marker covers no mutation door (above): the door was renamed, deleted or made private; remove the marker with it"
    failed=1
  fi
  status=0
  marked=$(python3 -I "$MARKERS" tier1 "$tier1" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' '
    /^STALE / { print "T1STALE " substr($0, 7); next }
    /^MALFORMED / { print "T1CLASS " substr($0, 11) " (not // tier1: survives — WHY)"; next }
    # path, the door, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($4 == "-") print "T1UNMARKED " $3 " (" $2 ")"
      else if ($4 != "survives") print "T1CLASS " $3 ": `" $4 "` is not survives"
      else if ($5 ~ /^[ \t]*$/) print "T1CLASS " $3 ": survives with no reason"
    }' | sort -u)
  if grep -q '^LEFTOPEN ' <<<"$report"; then
    grep '^LEFTOPEN ' <<<"$report"
    gate_error "public mutation path(s) that open a surgery scope and never close it (above). Every operator run on that body afterwards skips D1's tier-1 postcondition and nothing at runtime says so. Close it: Surgery::sweep_and_close / Body::leave_surgery_and_sweep is the door's postcondition (Surgery::close_gated with the door's tier-2 gate in one walk), close_already_checked / leave_surgery the spelling for a door that debug-asserts a stronger tier itself"
    failed=1
  fi
  if grep -q '^UNBACKED ' <<<"$report"; then
    grep '^UNBACKED ' <<<"$report"
    gate_error "public mutation path(s) that close a surgery scope WITHOUT the sweep and carry no whole-body debug assertion of their own (above). That close claims the door asserts tier 1 or stronger itself; a typed validate_closed(...).map_err(...) gate is not that claim. Use the sweeping close"
    failed=1
  fi
  if grep -q '^T1UNMARKED ' <<<"$verdicts"; then
    grep '^T1UNMARKED ' <<<"$verdicts"
    gate_error "public mutation path(s) that neither declare the tier-1 debug postcondition nor open a surgery scope nor say why tier 1 survives them (above). Call assert_euler_postcondition at the end of the door, open a surgery scope and close it with the sweep, or write '// tier1: survives — WHY' above the fn — and if the reason is that it does not survive, that is a finding, not a marker"
    failed=1
  fi
  if grep -qE '^T1(CLASS|STALE) ' <<<"$verdicts"; then
    grep -E '^T1(CLASS|STALE) ' <<<"$verdicts"
    gate_error "a tier1 marker that is not 'survives — WHY', or that covers no door needing one (above): a door that asserts tier 1 or scopes its surgery carries none, so remove it"
    failed=1
  fi
  if grep -qE '^(PIN|FLOOR) ' <<<"$report"; then
    grep -E '^(PIN|FLOOR) ' <<<"$report"
    gate_error "the door walk lost what it must see (above): either the door changed (move the pin, or re-measure DOORS_MEASURED for deleted doors) or the source read lost the call"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every public mutation door into a Body declares its pcurve posture at its site and keeps tier 1 or says why it survives ($(sed -n 's/^TOTAL //p' <<<"$report") in all)"
}

# A topo/src the walk will read: a lib.rs, twenty files, and a
# construction tier of forty-one methods. Four marked doors stand in for
# the pinned minters, three ring doors in euler_kill.rs, `mev`, and the
# staged merge the tier-1 pin reads.
gate_plant_clean() {
  local t=$1 i src=$1/crates/topo/src
  mkdir -p "$src"
  printf 'pub mod a;\n' > "$src/lib.rs"
  for i in $(seq 1 20); do printf 'pub fn filler%s() {}\n' "$i" > "$src/f$i.rs"; done
  {
    printf 'pub trait Construct {\n'
    for i in $(seq 1 41); do printf '    fn tier%s(&mut self) { self.go(); }\n' "$i"; done
    printf '    fn mfkrh(&mut self) { self.go(); }\n    fn mfkrh_minting(&mut self) { self.go(); }\n    fn mfkrh_plug(&mut self) { self.go(); }\n'
    printf '}\n'
  } > "$src/construction.rs"
  {
    for n in mint_pcurves mint_pcurves_of cyl_wall_sheet set_sheet_sense; do
      printf '// pcurve-posture: Maintains — the pass, or a builder over it\n// tier1: survives — a fixture\npub fn %s(b: &mut Body<f64>) {\n    mint_pcurves(b);\n}\n\n' "$n"
    done
  } > "$src/mints.rs"
  {
    printf 'impl Body<f64> {\n'
    for n in mfkrh mfkrh_minting mfkrh_plug; do
      printf '    // pcurve-posture: Transfers — a ring promoted\n    pub(crate) fn %s(&mut self) {\n        self.mfkrh_with();\n        self.assert_euler_postcondition();\n    }\n\n' "$n"
    done
    printf '    fn mfkrh_piece_with(&mut self) {\n        self.mfkrh_with();\n    }\n}\n'
  } > "$src/euler_kill.rs"
  printf 'impl Body<f64> {\n    // pcurve-posture: Neither — a primitive\n    pub fn mev(&mut self) {\n        self.assert_euler_postcondition();\n    }\n}\n' > "$src/euler.rs"
  printf 'fn merge_coplanar_faces_staged(b: &mut Body<f64>) {\n    let s = b.begin_surgery();\n    s.close_gated();\n}\n' > "$src/merge_faces.rs"
}

plant_unmarked() {
  printf 'impl Body<f64> {\n    // tier1: survives — a primitive\n    pub fn arrived(&mut self) {}\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_marked() {
  printf 'impl Body<f64> {\n    /// Docs.\n    #[must_use]\n    // pcurve-posture: Neither — a primitive\n    // tier1: survives — writes nothing tier 1 reads\n    pub fn arrived(&mut self) -> u8 {\n        0\n    }\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_bad_class() {
  printf 'impl Body<f64> {\n    // pcurve-posture: Keeps — no such posture\n    pub fn arrived(&mut self) {\n        self.assert_euler_postcondition();\n    }\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_tier1_unmarked() {
  printf 'impl Body<f64> {\n    // pcurve-posture: Neither — a primitive\n    pub fn arrived(&mut self) {}\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_tier1_on_asserting() {
  printf 'impl Body<f64> {\n    // pcurve-posture: Neither — a primitive\n    // tier1: survives — but it asserts\n    pub fn arrived(&mut self) {\n        self.assert_euler_postcondition();\n    }\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_left_open() {
  printf 'impl Body<f64> {\n    // pcurve-posture: Neither — a primitive\n    pub fn arrived(&mut self) {\n        self.begin_surgery();\n    }\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_unbacked() {
  printf 'impl Body<f64> {\n    // pcurve-posture: Neither — a primitive\n    pub fn arrived(&mut self) {\n        self.begin_surgery();\n        validate_closed(self).map_err(e)?;\n        self.leave_surgery();\n    }\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_scoped_doors() {
  printf 'impl Body<f64> {\n    // pcurve-posture: Neither — a primitive\n    pub fn swept(&mut self) {\n        let s = self.begin_surgery();\n        s.sweep_and_close();\n    }\n    // pcurve-posture: Neither — a primitive\n    pub fn backed(&mut self) {\n        self.begin_surgery();\n        debug_assert!(validate_closed(self).is_ok());\n        self.leave_surgery();\n    }\n}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_mev_lost() {
  sed -i 's/        self.assert_euler_postcondition();//' "$1/crates/topo/src/euler.rs"
  sed -i 's|    pub fn mev|    // tier1: survives — no longer asserts\n    pub fn mev|' "$1/crates/topo/src/euler.rs"
}

plant_stale() {
  printf '// pcurve-posture: Neither — a door that went private\nfn gone(b: &mut Body<f64>) {}\n' >> "$1/crates/topo/src/f1.rs"
}

plant_minting_mislabelled() {
  printf '// pcurve-posture: Neither — says it does not\npub fn sneaks(b: &mut Body<f64>) {\n    mint_pcurves_of(b, 0);\n}\n' >> "$1/crates/topo/src/f1.rs"
}

# A ring door the public walk does not reach, with no marker.
plant_unmarked_ring_door() {
  printf 'impl Body<f64> {\n    pub(crate) fn mfkrh_piece(&mut self) {\n        self.mfkrh_piece_with();\n    }\n}\n' >> "$1/crates/topo/src/euler_kill.rs"
}

# A pinned minter that stops reading as calling the pass.
plant_pin_lost() {
  sed -i 's/    mint_pcurves(b);/    other(b);/' "$1/crates/topo/src/mints.rs"
  sed -i 's/Maintains — the pass/Neither — the pass/' "$1/crates/topo/src/mints.rs"
}

# Not doors: a private fn, a fn-local pub fn, a pub fn taking `&self`,
# and a door's name in a comment.
plant_not_doors() {
  printf 'fn private(&mut self) {}\npub fn reads(&self) {}\npub fn host() {\n    pub fn local(b: &mut Body<f64>) {}\n}\n// pub fn commented(&mut self) {}\n' >> "$1/crates/topo/src/f2.rs"
}

plant_nothing() { :; }

gate_selftest() {
  # The clean tree holds eight doors, not the real tree's count.
  GATE_SELFTEST_ARGS=(--doors-measured 8)
  gate_selftest_clean
  gate_selftest_case "declare no pcurve posture" plant_unmarked
  gate_selftest_case "declare no pcurve posture" plant_unmarked_ring_door
  gate_selftest_case "is not a posture" plant_bad_class
  gate_selftest_case "covers no mutation door" plant_stale
  gate_selftest_case "calls the minting pass but whose marker says otherwise" plant_minting_mislabelled
  gate_selftest_case "no longer reads as calling the minting pass" plant_pin_lost
  gate_selftest_case "nor say why tier 1 survives them" plant_tier1_unmarked
  gate_selftest_case "covers no door needing one" plant_tier1_on_asserting
  gate_selftest_case "open a surgery scope and never close it" plant_left_open
  gate_selftest_case "WITHOUT the sweep" plant_unbacked
  gate_selftest_case "mev\` no longer reads as declaring" plant_mev_lost
  gate_selftest_passes "a swept door and a door closing under its own debug assertion" plant_scoped_doors
  gate_selftest_passes "a marked door below its doc and attributes" plant_marked
  GATE_SELFTEST_ARGS=(--doors-measured 11)
  gate_selftest_case "the walk found 8 door(s) against 11 measured" plant_nothing
  GATE_SELFTEST_ARGS=(--doors-measured 8)
  gate_selftest_passes "a private fn, a fn-local pub fn, a reader and a comment" plant_not_doors
  printf '%s selftest OK: passes a clean tree of marked doors (minters and ring doors), a marked door below its attributes, and non-doors (private, fn-local, &self, prose); fires on an unmarked door, an unmarked ring door, a class that is no posture, a stale marker, a minting door marked otherwise, a pinned minter that stops reading as minting, a walk below its floor, a door neither asserting nor scoped nor marked tier1, a tier1 marker on an asserting door, a scope left open, a non-sweeping close with no debug assertion, and mev no longer asserting\n' "$(gate_name)"
}

# `--doors-measured N` is this gate's own flag (the self-test's tree is
# not the real one), taken out of argv before lib.sh's parser sees it.
GATE_ARGV=()
while [ $# -gt 0 ]; do
  case "$1" in
    --doors-measured) DOORS_MEASURED=${2:?}; shift 2 ;;
    *) GATE_ARGV+=("$1"); shift ;;
  esac
done
gate_parse_args ${GATE_ARGV[@]+"${GATE_ARGV[@]}"}
gate_main
