#!/usr/bin/env bash
# viewer-rosters.sh — four readings in `crates/viewer/src` that need a
# decision each time carry it at their site, read by `site_markers.py`
# (the census rule, `scripts/gates/README.md`). ONE home; ci.yml's `lint`
# job runs every gate in this directory.
#
# THE FOUR CENSUSES, each a marker word with the one class `admitted`:
#
#  - `failure-read` — every production read of a node's failure
#    (`RowStatus::Failed`, `NodeResult::Failed`, `node_error`,
#    `own_error`). A failure's words have one drawer, the status
#    section (`pane/status.rs`), and the viewport's callout draws the
#    failure value; any other reader says why it reads one (which site
#    to light, which glyph) and that it says no word. The drawer is
#    called once, by `node_status_ui`, which `pane/properties.rs` calls
#    twice, never in one frame: under the selection's name, and, with a
#    tool open, under a failed selection's; a status's badge word is
#    drawn by the status line's verdict alone (`status.badge` in
#    `pane/status.rs`). Those call sites are pinned below.
#  - `select-pick` — every production `SessionOp::Select`. Only a pick
#    feeds an open tool (`Tools::feed` reads only `Select`), so a link
#    door hands `SessionOp::Follow`; a Select says why it is a pick, or
#    that it reads the op rather than making one. The link doors (the
#    app, the frame, the graph, Properties, the status pane and the
#    view pane) must each still hand a `Follow`. What it cannot see: a
#    door that hands `Follow` where a pick was meant.
#  - `docless-speaker` — every production sentence with no document to
#    say it by (`Speaker::TAG`, `Labelled`). A sentence about a document
#    speaks by it (`Speaker::of`); one that cannot says why.
#  - `standing-read` — every call of a kernel door whose refusal carries
#    a `NodeStanding` (STANDING_DOORS below) that neither sits inside a
#    re-read as drawn (`standing_as_drawn(`, `resolution_as_drawn(`,
#    `interrogation_as_drawn(`) nor has one after it in its statement, so it
#    shows the standing the tree does not. A door that is a word is
#    matched whole, and `.product(` is the slot's accessor, not the
#    gather. This census reads every file under `src`, test modules
#    included, as the test it replaces did.
#
# The first three read production code only (`production_sites.py`:
# test-only items and test-mounted files out). Each reds on a site with
# no marker, a marker of another class or with no reason, and a marker
# no site of its census is under (stale).
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MARKERS="$HERE/site_markers.py"
CENSUSES=(failure-read select-pick docless-speaker standing-read)

gate() {
  gate_require_crate_sources
  local src=crates/viewer/src
  if [ ! -d "$src" ]; then
    gate_error "$(gate_name): $src is not there under $PWD — the gate read nothing, which is not a pass"
    exit 1
  fi
  local dir=$GATE_VIEW_FILE.viewer
  mkdir -p "$dir"
  local report status=0
  report=$(python3 -I - "$HERE" "$src" "$dir" <<'PY'
import glob, os, re, sys
sys.path.insert(0, sys.argv[1])
import production_sites as ps, rust_strip
src, out = sys.argv[2], sys.argv[3]
WORDS = {
    "failure-read": ["RowStatus::Failed", "NodeResult::Failed", "node_error", "own_error"],
    "select-pick": ["SessionOp::Select"],
    "docless-speaker": ["Speaker::TAG", "Labelled"],
}
STANDING_DOORS = [".usable(", ".built(", "resolve(RunCtx", "face_frame(", "face_carrier_kind(",
                  "NodePick::build_all", "patch_names(", "boundary_names(", "product_recorded(",
                  "product(", "pick_face(", "pick_front(", "mark_in_front(", "run_checks_at_rest_on("]
REREADS = ["standing_as_drawn(", "resolution_as_drawn(", "interrogation_as_drawn("]
files = sorted(glob.glob(os.path.join(src, "**/*.rs"), recursive=True))
blank = {f: rust_strip.blank(open(f, encoding="utf-8").read()) for f in files}


def ident_of(needle):
    return re.findall(r"[A-Za-z_][A-Za-z0-9_.:]*[A-Za-z0-9_]|[A-Za-z_]", needle)[-1].split("::")[-1].split(".")[-1]


def write_site(fh, path, line, col, needle):
    code = blank[path].split("\n")[line - 1]
    word = ident_of(needle)
    end = col + len(needle)
    ordinal = len(re.findall(r"(?<![A-Za-z0-9_])" + re.escape(word) + r"(?![A-Za-z0-9_])", code[:end]))
    fh.write(f"{path}\t{line}\t{word}\t{max(ordinal, 1)}\t{os.path.relpath(path, src)}\t{code.replace(chr(9), ' ')}\n")


counts = {}
for census, words in WORDS.items():
    with open(os.path.join(out, census), "w", encoding="utf-8") as fh:
        found = ps.sites(src, words)
        counts[census] = len(found)
        for rel, line, word, col in found:
            write_site(fh, os.path.join(src, rel), line, col, word)


def statement_end(code, at):
    depth = 0
    for i in range(at, len(code)):
        c = code[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth < 0:
                return i
        elif c == ";" and depth == 0:
            return i
    return len(code)


calls = 0
with open(os.path.join(out, "standing-read"), "w", encoding="utf-8") as fh:
    n = 0
    for path in files:
        code = blank[path]
        spans = []
        for r in REREADS:
            at = code.find(r)
            while at != -1:
                o = at + len(r) - 1
                e = ps.balanced_end(code, o)
                spans.append((o, e if e is not None else len(code)))
                at = code.find(r, at + 1)
        for door in STANDING_DOORS:
            at = code.find(door)
            while at != -1:
                skip = door[0].isalpha() and ((at > 0 and ps.identish(code[at - 1])) or (door == "product(" and code[:at].endswith(".")))
                if not skip:
                    calls += 1
                    inside = any(a <= at <= b for a, b in spans)
                    rest = code[at:statement_end(code, at)]
                    if not inside and not any(r in rest for r in REREADS):
                        line = code.count("\n", 0, at) + 1
                        col = at - (code.rfind("\n", 0, at) + 1)
                        write_site(fh, path, line, col, door)
                        n += 1
                at = code.find(door, at + 1)
    counts["standing-read"] = n
print(f"CALLS {calls}")
if calls < 16:
    print(f"PIN the standing-door census found only {calls} door call(s): it no longer reads the doors it names")
# The drawer's callers and the badge, and the link doors' Follows.
def callers(word):
    out_ = []
    for rel, line, _, _ in ps.sites(src, [word]):
        text = open(os.path.join(src, rel), encoding="utf-8").read().split("\n")[line - 1]
        if f"fn {word}" not in text:
            out_.append(rel)
    return out_
for word, want, why in [
    ("status_ui", ["pane/status.rs"], "the drawer is called once, by the method that hands it the selected node"),
    ("node_status_ui", ["pane/properties.rs"] * 2, "and that method under the node's name in Properties alone: the selection's, or a failed one's under an open tool"),
    ("status.badge", ["pane/status.rs"], "a status's badge word is drawn by the status line's verdict alone"),
]:
    got = callers(word)
    if got != want:
        print(f"PIN `{word}` is called from {got}, not {want}: {why}")
follows = {rel for rel, _, _, _ in ps.sites(src, ["SessionOp::Follow"])}
for door in ["app.rs", "frame.rs", "pane/graph.rs", "pane/properties.rs", "pane/status.rs", "pane/view.rs"]:
    if door not in follows:
        print(f"PIN {door} no longer hands its links as `SessionOp::Follow`")
with open(os.path.join(out, "files"), "w", encoding="utf-8") as fh:
    fh.write("\n".join(files) + "\n")
with open(os.path.join(out, "lines"), "w", encoding="utf-8") as fh:
    for path in files:
        for n_, row in enumerate(blank[path].split("\n"), 1):
            if row.strip():
                fh.write(f"{path}:{n_}:{row}\n")
for c, n_ in counts.items():
    print(f"TOTAL {c} {n_}")
PY
  ) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the viewer censuses' reader" "$status"
  local census marked verdicts failed=0
  for census in "${CENSUSES[@]}"; do
    status=0
    marked=$(python3 -I "$MARKERS" "$census" "$dir/$census" "$dir/lines" "$dir/files") || status=$?
    [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py, $census)" "$status" "What it did not read is unknown."
    verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v C="$census" '
      /^STALE / { print "STALE " C ": " substr($0, 7); next }
      /^MALFORMED / { print "CLASS " C ": " substr($0, 11) " (not // " C ": admitted — WHY)"; next }
      # path, the file under src, FILE:LINE, CLASS, REASON
      NF >= 4 {
        if ($4 == "-") print "UNMARKED " C ": " $3
        else if ($4 != "admitted") print "CLASS " C ": " $3 ": `" $4 "` is not admitted"
        else if ($5 ~ /^[ \t]*$/) print "CLASS " C ": " $3 ": admitted with no reason"
      }' | sort -u)
    if grep -q '^UNMARKED ' <<<"$verdicts"; then
      grep '^UNMARKED ' <<<"$verdicts"
      gate_error "a $census site in the viewer carries no marker (above): read through the one door (the header says which), or write '// $census: admitted — WHY' on its line or above it in the same statement"
      failed=1
    fi
    if grep -qE '^(CLASS|STALE) ' <<<"$verdicts"; then
      grep -E '^(CLASS|STALE) ' <<<"$verdicts"
      gate_error "a $census marker is not 'admitted — WHY', or covers no $census site (above): remove it with the site it was about"
      failed=1
    fi
  done
  if grep -q '^PIN ' <<<"$report"; then
    grep '^PIN ' <<<"$report"
    gate_error "a reading the viewer's censuses pin moved (above)"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "the viewer's failure reads, Selects, docless speakers and unread standing doors are each marked at their site ($(sed -n 's/^TOTAL //p' <<<"$report" | tr '\n' ',' | sed 's/,$//; s/,/, /g'))"
}

# A viewer src whose pins hold and whose every census site is marked.
gate_plant_clean() {
  local s=$1/crates/viewer/src
  mkdir -p "$s/pane"
  printf 'fn drawn() {\n' > "$s/doors.rs"
  for i in $(seq 1 16); do printf '    let a%s = standing_as_drawn(ev.usable(n));\n' "$i" >> "$s/doors.rs"; done
  printf '}\n' >> "$s/doors.rs"
  printf 'pub fn status_ui() {}\npub fn node_status_ui() {\n    status_ui();\n}\nfn verdict(status: S) {\n    status.badge();\n    go(SessionOp::Follow(n));\n    // failure-read: admitted — the one drawer\n    let RowStatus::Failed { .. } = s;\n}\n' > "$s/pane/status.rs"
  printf 'fn props() {\n    node_status_ui();\n    node_status_ui();\n    go(SessionOp::Follow(n));\n}\n' > "$s/pane/properties.rs"
  for f in app.rs frame.rs pane/graph.rs pane/view.rs; do printf 'fn link() {\n    go(SessionOp::Follow(n));\n}\n' > "$s/$f"; done
  printf 'fn pick() {\n    // select-pick: admitted — the viewport pick itself\n    go(SessionOp::Select(n));\n}\n' > "$s/pickindex.rs"
}

plant_unmarked_failure() {
  printf 'fn f() {\n    let e = n.node_error();\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_unmarked_select() {
  printf 'fn f() {\n    go(SessionOp::Select(n));\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_unmarked_speaker() {
  printf 'fn f() {\n    display_said(self, Speaker::TAG, f);\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_unmarked_standing() {
  printf 'fn f() {\n    let b = ev.built(n).is_err();\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_marked_all() {
  printf 'fn f() {\n    // failure-read: admitted — which glyph\n    let e = n.node_error();\n    // docless-speaker: admitted — a Display\n    display_said(self, Speaker::TAG, f);\n    // standing-read: admitted — asks only is_err\n    let b = ev.built(n).is_err();\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

# Not sites: a test module's Select, a test-only item's failure read,
# prose, `.product(` the accessor, and a door shared with a re-read.
plant_not_sites() {
  printf '#[cfg(test)]\nmod tests {\n    fn t() {\n        go(SessionOp::Select(n));\n    }\n}\n#[cfg(any(test, feature = "test-support"))]\nfn helper() {\n    let e = n.node_error();\n}\n// SessionOp::Select in prose\nfn g() {\n    let p = doc.product(n);\n    let k = standing_as_drawn(ev.usable(n));\n    let j = ev.built(n).map(resolution_as_drawn(x));\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_stale() {
  printf 'fn f() {\n    // select-pick: admitted — a Select that went\n    let x = 1;\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_bad_class() {
  printf 'fn f() {\n    // select-pick: pick — another class\n    go(SessionOp::Select(n));\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_drawer_called_twice() {
  printf 'fn again() {\n    status_ui();\n}\n' >> "$1/crates/viewer/src/frame.rs"
}

plant_link_selects() {
  printf 'fn link() {\n    // select-pick: admitted — no longer a link\n    go(SessionOp::Select(n));\n}\n' > "$1/crates/viewer/src/pane/view.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "a failure-read site in the viewer carries no marker" plant_unmarked_failure
  gate_selftest_case "a select-pick site in the viewer carries no marker" plant_unmarked_select
  gate_selftest_case "a docless-speaker site in the viewer carries no marker" plant_unmarked_speaker
  gate_selftest_case "a standing-read site in the viewer carries no marker" plant_unmarked_standing
  gate_selftest_case "covers no select-pick site" plant_stale
  gate_selftest_case "is not admitted" plant_bad_class
  gate_selftest_case "\`status_ui\` is called from" plant_drawer_called_twice
  gate_selftest_case "pane/view.rs no longer hands its links" plant_link_selects
  gate_selftest_passes "a marked site of each census" plant_marked_all
  gate_selftest_passes "a test module, a test-only item, prose, the product accessor and doors inside or before a re-read" plant_not_sites
  printf '%s selftest OK: passes a clean viewer, a marked site of each census, and non-sites (a test module, a test-only item, prose, the product accessor, a door inside or before a re-read); fires on an unmarked failure read, Select, docless speaker and standing door, a stale marker, a marker of another class, the drawer called twice, and a link door that stops handing Follow\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
