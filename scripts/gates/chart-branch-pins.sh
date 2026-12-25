#!/usr/bin/env bash
# chart-branch-pins.sh — no file outside the mint pins a joint's chart
# branch unmarked. ONE home; ci.yml's `lint` job runs every gate in this
# directory.
#
# THE RULE (DESIGN `[one-way.places]`). A loop's one chart position is
# its `Lift`, and the one decision of a joint's branch is `decide_joint`
# (`topo/src/pcurves/decision.rs`). Two kinds of site pin a branch
# again, and each outside the mint carries a marker at its site,
# `// chart-branch: CLASS — WHY`, saying what it is (the census rule,
# `scripts/gates/README.md`):
#
#   mover   a use of a mover or reader the decision is built from —
#           `.shift_branch(`, `shift_v_branch(`, `sphere_twin(`,
#           `lever_periods(`, `branches_astride_as(`, `unwrap_tie(` —
#           outside `topo/src/pcurves.rs` and `topo/src/pcurves/`.
#           `unwrap_tie` has no use left: the curved mesh lane's own
#           placement of a pole junction retired with that lane, and
#           the spelling stays so a second one reds.
#   maker   a construction of a `JointElement` from a deck. An element
#           is what `decide_joint` returns, the identity, or a sum of
#           stored ones (`joint.rs`'s own algebra); a new construction
#           is a second decision of a joint's branch. In
#           `pcurves/decision.rs` a construction must sit in
#           `decide_joint`, where it needs no marker, and one in any
#           other function there reds whether marked or not. The type's
#           own declaration (`struct JointElement(`) is no construction.
#
# A new site reds until it reads the loop's `Lift` instead or carries its
# marker, and a marker whose site went is stale and reds. The marker is
# read by `site_markers.py`: on the site's line or above it in the same
# statement, the nearest one wins.
#
# WHAT IS READ: every `crates/*/src/**/*.rs`, comments and string
# literals out, inline test modules and test-only files included — save
# the mint's rows, the modules `topo/src/pcurves.rs` declares under
# `#[cfg(test)]`, which state elements to compare against.
#
# WHAT THIS GATE CANNOT SEE: a walk that places a loop's edges on a
# branch with arithmetic of its own, spelling none of the movers and
# making no element. It would NOT have caught the walk the lift's unit
# retired, `mesh::trimmed`'s `choose_pole_azimuths`, which added and
# subtracted `TAU` on chart coordinates. Two such walks are known to
# remain, both below `topo` and reading no body:
# `geom_brep::props::quad::rotational`'s `loop_lifts`, and
# `geom_brep::chart_singularity::walk_loop`
# (`work/quad/props-and-tier-3-each-derive-a-loops-chart-position-again.md`).
# Two more, in `mesh`, move a polygon point of a loop the lift placed by
# a period or onto a singular row with `geom_core::Period::near`:
# `trimmed::on_their_rows` and `trimmed::one_location_per_branch`
# (`work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md`).
# What stops the next one is review against DESIGN `[one-way.places]`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.branch-sites lines=$GATE_VIEW_FILE.branch-lines files=$GATE_VIEW_FILE.branch-files
  local report
  if ! report=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402
from rust_strip import matching  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
MINT = "crates/topo/src/pcurves.rs"
MINT_DIR = "crates/topo/src/pcurves/"
DECISION = "crates/topo/src/pcurves/decision.rs"
METHOD = "shift_branch"
FNS = ("shift_v_branch", "sphere_twin", "lever_periods", "branches_astride_as", "unwrap_tie")
MOVER = re.compile(r"\.(" + METHOD + r")\(|(?<![\w])(" + "|".join(FNS) + r")\(")
ELEMENT = "JointElement"
MAKER = re.compile(r"(?<![\w])(?<!struct )(" + ELEMENT + r")\(")
CFG_TEST_MOD = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;")
FN = re.compile(r"\bfn\s+(\w+)[^{;]*\{")


def strip(text):
    return rust_strip.strip(text, literal_newlines=True)


rows = set()
if os.path.exists(MINT):
    for m in CFG_TEST_MOD.finditer(strip(open(MINT, encoding="utf-8").read())):
        rows.add(MINT_DIR + m.group(1) + ".rs")

files = sorted(glob.glob("crates/*/src/**/*.rs", recursive=True))
read = []
with open(sites_path, "w", encoding="utf-8") as sites, open(lines_path, "w", encoding="utf-8") as view:
    for path in files:
        if path in rows:
            continue
        read.append(path)
        code = strip(open(path, encoding="utf-8").read())
        lines = code.split("\n")
        in_mint = path == MINT or path.startswith(MINT_DIR)
        found = []
        if not in_mint and any(name in code for name in (METHOD, *FNS)):
            found += [(m, "mover", m.group(1) or m.group(2)) for m in MOVER.finditer(code)]
        for m in MAKER.finditer(code) if ELEMENT in code else ():
            if path == DECISION:
                fns = [(f.group(1), f.end() - 1, matching(code, f.end() - 1)) for f in FN.finditer(code)]
                inside = [f for f in fns if f[1] < m.start() <= f[2]]
                owner = min(inside, key=lambda f: f[2] - f[1])[0] if inside else "no function"
                if owner != "decide_joint":
                    n = code.count("\n", 0, m.start()) + 1
                    print(f"OUTSIDE {path}:{n}: an element is made from a deck in `{owner}`, not in `decide_joint`")
                continue
            if in_mint:
                continue
            found.append((m, "maker", ELEMENT))
        for m, kind, word in found:
            # A site as `site_markers.py` reads it: the file, its line, the
            # spelling's name, its ordinal among that name's words on the
            # line, its kind, and the line.
            n = code.count("\n", 0, m.start()) + 1
            row_start = code.rfind("\n", 0, m.start()) + 1
            ordinal = len(re.findall(r"(?<![A-Za-z0-9_])" + word + r"(?![A-Za-z0-9_])", code[row_start:m.end()]))
            sites.write(f"{path}\t{n}\t{word}\t{ordinal}\t{kind}\t{lines[n - 1].replace(chr(9), ' ')}\n")
        if found:
            view.write(rust_strip.records(path, lines))
with open(files_path, "w", encoding="utf-8") as fh:
    fh.write("\n".join(read) + "\n")
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  local failed=0
  if grep -q '^OUTSIDE ' <<<"$report"; then
    grep '^OUTSIDE ' <<<"$report"
    gate_error "a JointElement is constructed in the mint outside decide_joint (above): an element is what decide_joint returns, the identity, or a sum of stored elements"
    failed=1
  fi
  local marked status=0
  marked=$(python3 -I "$MARKERS" chart-branch "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts total
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // chart-branch: CLASS — WHY)"; next }
    # path, the kind, FILE:LINE, CLASS, REASON
    NF >= 4 {
      n++
      if ($4 == "-") print "UNMARKED " $3 " (" $2 ")"
      else if ($4 != $2) print "CLASS " $3 ": the marker says `" $4 "` where the site is a " $2
      else if ($5 ~ /^[ \t]*$/) print "CLASS " $3 ": " $4 " with no reason"
    }
    END { print "COUNT " n + 0 }' | sort -u)
  total=$(sed -n 's/^COUNT //p' <<<"$verdicts")
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a file outside the mint pins a joint's chart branch with no marker (above) — read the loop's Lift instead, or mark the site '// chart-branch: mover|maker — WHY' with what it is"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a chart-branch marker names another kind than its site, has no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a chart-branch marker covers no mover or maker (above; the walk up from every site stops before it, or its site is gone): remove it with the site it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every chart-branch mover and JointElement construction outside the mint is marked ($total in all)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/topo/src/pcurves"
  printf '#[cfg(test)]\nmod lift_rows;\nmod decision;\npub fn shift_v_branch(i: Image) -> Image { i.shift_branch(1, p) }\n' > "$1/crates/topo/src/pcurves.rs"
  printf 'pub fn decide_joint(d: Deck) -> JointElement {\n    JointElement(d)\n}\n' > "$1/crates/topo/src/pcurves/decision.rs"
  printf 'fn row() { let e = JointElement(deck); let i = img.shift_branch(1, p); }\n' > "$1/crates/topo/src/pcurves/lift_rows.rs"
  printf 'pub struct JointElement(pub Deck);\n' > "$1/crates/topo/src/joint.rs"
}

plant_mover() {
  printf 'pub fn moved(i: Image) -> Image {\n    i.shift_branch(1, p)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# Each free mover, called alone in its file.
FREE_MOVERS=(shift_v_branch sphere_twin lever_periods branches_astride_as unwrap_tie)
plant_free_mover() {
  mkdir -p "$2/crates/planted/src"
  printf 'pub fn tied(i: Image) -> Image {\n    %s(i)\n}\n' "$1" > "$2/crates/planted/src/lib.rs"
}

plant_maker() {
  printf 'pub fn made(d: Deck) -> JointElement {\n    JointElement(d)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() {
  printf 'pub fn moved(i: Image, d: Deck) -> (Image, JointElement) {\n    (\n        // chart-branch: mover — a row moving an image a period\n        i.shift_branch(1, p),\n        // chart-branch: maker — a fixture stating a wrong element\n        JointElement(d),\n    )\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_wrong_kind() {
  printf 'pub fn made(d: Deck) -> JointElement {\n    // chart-branch: mover — not what it is\n    JointElement(d)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn gone() -> u8 {\n    // chart-branch: mover — a site that went\n    1\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_maker_outside_decide_joint() {
  printf 'pub fn other(d: Deck) -> JointElement {\n    // chart-branch: maker — marked, still outside\n    JointElement(d)\n}\n' >> "$1/crates/topo/src/pcurves/decision.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "with no marker" plant_mover
  local mover
  for mover in "${FREE_MOVERS[@]}"; do
    gate_selftest_case --also "UNMARKED crates/planted/src/lib.rs:2 (mover)" "with no marker" plant_free_mover "$mover"
  done
  gate_selftest_case "with no marker" plant_maker
  gate_selftest_case "where the site is a maker" plant_wrong_kind
  gate_selftest_case "covers no mover or maker" plant_stale
  gate_selftest_case "not in \`decide_joint\`" plant_maker_outside_decide_joint
  gate_selftest_passes "a marked mover and a marked maker" plant_marked
  printf '%s selftest OK: passes a clean fixture (the mint'"'"'s movers, decide_joint'"'"'s construction, the type'"'"'s declaration and the mint'"'"'s rows) and a marked mover and maker; fires on an unmarked mover (the method, and each free one alone in its file), an unmarked maker, a marker of the wrong kind, a stale marker and a construction in the mint outside decide_joint\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
