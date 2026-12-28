#!/usr/bin/env bash
# mesh-eps-reads.sh — every production read of the kernel ε in `mesh`
# carries a marker at its site, `// eps-read: CLASS — WHY`, naming what
# the read does with the band. The census rule (`scripts/gates/README.md`):
# a site says why where it stands, not in a stored count.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (D9, `docs/DESIGN.md` `[tolerance.chordal]`). The mesh layer
# never reads ε for sizing: δ sizes every lane, and ε reaches `mesh` as
# `sizing::Eps`, a band minted once at the `Tol` seam (`Eps::at`) whose
# only operations are `dominates`, `pad` and `digest`. A read that
# classifies (chooses between outcomes) owes D9's guard that an ε flip
# cannot move emitted coordinates with δ held fixed. This gate holds
# where the reads are and what each one is, so a new read is in the
# diff with its class beside it.
#
# THE CLASSES. The set is closed, and there is NO sizing class: a step,
# a grid or a count sized by ε is what D9 rules out, and a marker naming
# `sizing` is refused.
#   seam      the band's one mint, `Tol::eps()` in `sizing::Eps::at`;
#             exactly one site carries it
#   classify  the read chooses between outcomes (a typed refusal, a
#             panic, a polygon); WHY says what it chooses and whether
#             an emitted coordinate can move with it
#   measure   the read scales a published measurement, and no mesh
#             coordinate moves with it
#   digest    the band's bits folded into a key (the patch memo's), not
#             a decision
#
# WHAT IS A SITE, in every `crates/mesh/src/**/*.rs`, comments and
# literals out, `#[cfg(test)]` modules out, files a `#[cfg(test)] mod
# NAME;` mounts (with their directory) out, `_rows.rs`, `_fuzz.rs` and
# `test_support*` files out:
#   `.eps(` and `Tol::eps(`                  — the raw scalar off a `Tol`
#   `.get().eps`                             — the raw field off the
#                                              committed tolerance
#   `.zero(`, `.escalate(`, `Band::zero(`,   — a `Band`'s edges as raw
#   `Band::escalate(`                          numbers
#   `.dominates(`, `.pad(`, `.digest(`, and  — `Eps`'s operations
#   their `Eps::` paths
# whitespace allowed before the paren.
#
# BLIND SPOTS. The committed tolerance held under a name and its field
# read later (`let t = tol.get(); t.eps`) is not matched; nothing in the
# crate is written that way, and `Eps::at` is the door. A band's edges
# read through a path other than `Band::` (`geom_core::Band::zero` is
# read, `<Band>::zero` is not), a function pointer (`.map(Band::zero)`
# is read only if spelled with the call), or a macro's expansion. `Eps`'s
# `Display`, which round-trips the band (`sizing::Eps`'s header says why
# that door is acceptable). WHAT THIS GATE DOES NOT ENFORCE: that the
# class is true; the marker is in the diff, and review is where it is
# held.
#
# THE MARKER is read by `site_markers.py`: on the site's line or above
# it in the same statement, the nearest one wins, so one marker covers
# every site of its statement below it.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CLASSES_RE='^(seam|classify|measure|digest)$'

gate() {
  gate_require_crate_sources
  [ -d crates/mesh/src ] || {
    gate_error "$(gate_name): crates/mesh/src is missing under $PWD — the gate's subject is gone, which is not a pass"
    exit 1
  }
  local sites=$GATE_VIEW_FILE.eps-sites lines=$GATE_VIEW_FILE.eps-lines files=$GATE_VIEW_FILE.eps-files
  local total
  if ! total=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
CALL = re.compile(
    r"(?:\.|\bTol::)(eps)\s*\("
    r"|\.get\(\)\s*\.(eps)\b(?!\s*\()"
    r"|(?:\.|\bBand::)(zero|escalate)\s*\("
    r"|(?:\.|\bEps::)(dominates|pad|digest)\s*\("
)
TEST_NAME = re.compile(r"(?:_rows|_fuzz)\.rs$|^test_support")


def strip(text):
    return rust_strip.strip(text, literal_newlines=True)


def matching(text, at):
    depth = 0
    for i in range(at, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i
    return len(text) - 1


CFG_TEST = r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*"


def without_test_mods(text):
    """The text with every `#[cfg(test)] mod NAME { .. }` blanked, its
    newlines kept, so a line keeps its number."""
    out, at = [], 0
    for m in re.finditer(CFG_TEST + r"\{", text):
        if m.start() < at:
            continue
        out.append(text[at:m.start()])
        end = matching(text, m.end() - 1) + 1
        out.append("\n" * text.count("\n", m.start(), end))
        at = end
    out.append(text[at:])
    return "".join(out)


files = sorted(glob.glob("crates/mesh/src/**/*.rs", recursive=True))
code = {p: strip(open(p, encoding="utf-8").read()) for p in files}
test_only = set()
test_dirs = set()
for path, text in code.items():
    d, stem = os.path.dirname(path), os.path.basename(path)[:-3]
    base = d if stem in ("lib", "mod", "main") else os.path.join(d, stem)
    for m in re.finditer(CFG_TEST + ";", text):
        test_only.add(os.path.join(base, m.group(1) + ".rs"))
        test_dirs.add(os.path.join(base, m.group(1)) + os.sep)

total = 0
read = []
with open(sites_path, "w", encoding="utf-8") as sites, open(lines_path, "w", encoding="utf-8") as view:
    for path in files:
        if (path in test_only or TEST_NAME.search(os.path.basename(path))
                or any(path.startswith(d) for d in test_dirs)):
            continue
        read.append(path)
        rows = without_test_mods(code[path]).split("\n")
        for n, row in enumerate(rows, 1):
            if row.strip():
                view.write(f"{path}:{n}:{row}\n")
            # A site as `site_markers.py` reads it: the file, its line, the
            # word matched, its ordinal among that word's matches on the
            # line, and the line's text.
            seen = {}
            for m in CALL.finditer(row):
                word = next(g for g in m.groups() if g)
                seen[word] = seen.get(word, 0) + 1
                text = row.replace("\t", " ")
                sites.write(f"{path}\t{n}\t{word}\t{seen[word]}\t{text}\n")
                total += 1
with open(files_path, "w", encoding="utf-8") as fh:
    fh.write("\n".join(read) + "\n")
print(total)
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  local marked status=0
  marked=$(python3 -I "$MARKERS" eps-read "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // eps-read: CLASS — WHY)"; next }
    NF >= 4 {
      if ($3 == "-") print "UNMARKED " $2
      else if ($3 == "sizing") print "CLASS " $2 ": mesh never reads ε for sizing (D9, [tolerance.chordal]); size by δ"
      else if ($3 !~ OK) print "CLASS " $2 ": `" $3 "` is not a class (the header lists them)"
      else if ($4 ~ /^[ \t]*$/) print "CLASS " $2 ": " $3 " with no reason"
      else if ($3 == "seam") print "SEAM " $2
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a production ε read in mesh carries no marker (above) — take ε through sizing::Eps (minted at Eps::at) and mark the read '// eps-read: CLASS — WHY', on its line or above it in the same statement; the classes are seam|classify|measure|digest, and there is no sizing class"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "an eps-read marker has a class the header does not list, no reason, or does not parse (above)"
    failed=1
  fi
  local seams
  seams=$(grep -c '^SEAM ' <<<"$verdicts" || true)
  if [ "$seams" != 1 ]; then
    grep '^SEAM ' <<<"$verdicts" || true
    gate_error "mesh has $seams ε reads marked seam (above) — the band is minted once, at sizing::Eps::at, and every other read goes through Eps"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "an eps-read marker covers no ε read (above; the walk up from every read stops before it, or its read is gone): remove it with the read it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every production ε read in mesh is marked with its class ($total in all, one seam)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/mesh/src"
  printf 'pub struct Eps(f64);\nimpl Eps {\n    pub fn at(tol: Tol) -> Self {\n        // eps-read: seam — the band'"'"'s one mint\n        Self(tol.eps())\n    }\n}\n' \
    > "$1/crates/mesh/src/sizing.rs"
}

plant_unmarked() {
  printf 'pub fn f(e: Eps, x: f64) -> bool {\n    e.dominates(x)\n}\n' >> "$1/crates/mesh/src/sizing.rs"
}

plant_marked() {
  printf 'pub fn f(e: Eps, x: f64) -> bool {\n    // eps-read: classify — a tie or two arcs; no coordinate moves\n    e.dominates(x)\n}\n' >> "$1/crates/mesh/src/sizing.rs"
}

plant_marked_on_its_line() {
  printf 'pub fn f(e: Eps, x: f64) -> f64 {\n    x / e.pad(x) // eps-read: measure — a published ratio\n}\n' >> "$1/crates/mesh/src/sizing.rs"
}

plant_sizing() {
  printf 'pub fn f(e: Eps, x: f64) -> f64 {\n    // eps-read: sizing — a step from the band\n    e.pad(x)\n}\n' >> "$1/crates/mesh/src/sizing.rs"
}

plant_unknown_class() {
  printf 'pub fn f(e: Eps, x: f64) -> f64 {\n    // eps-read: fine — no such class\n    e.pad(x)\n}\n' >> "$1/crates/mesh/src/sizing.rs"
}

plant_second_seam() {
  printf 'pub fn g(tol: Tol) -> f64 {\n    // eps-read: seam — a second mint\n    tol.get().eps\n}\n' >> "$1/crates/mesh/src/memo.rs"
}

plant_raw_field() {
  printf 'pub fn g(tol: Tol) -> f64 {\n    tol.get().eps\n}\n' >> "$1/crates/mesh/src/memo.rs"
}

plant_band_edge() {
  printf 'pub fn g(band: Band) -> f64 {\n    2.0 * band.escalate()\n}\n' >> "$1/crates/mesh/src/memo.rs"
}

plant_stale() {
  printf 'pub fn f(x: f64) -> f64 {\n    // eps-read: measure — a read that went\n    x\n}\n' >> "$1/crates/mesh/src/sizing.rs"
}

plant_no_seam() {
  printf 'pub struct Eps(f64);\n' > "$1/crates/mesh/src/sizing.rs"
}

# A comment, a string, a test module, a `_rows.rs` file, a file a test
# module mounts, and another crate are not mesh's production reads.
plant_not_sites() {
  printf '// tol.eps()\npub const S: &str = "e.pad(1.0)";\n#[cfg(test)]\nmod tests {\n    fn f(t: Tol) -> f64 { t.eps() }\n}\n' \
    >> "$1/crates/mesh/src/sizing.rs"
  printf 'fn f(b: Band) -> f64 { b.zero() }\n' > "$1/crates/mesh/src/band_rows.rs"
  printf '#[cfg(test)]\nmod probes;\n' > "$1/crates/mesh/src/lib.rs"
  printf 'fn f(t: Tol) -> f64 { t.get().eps }\n' > "$1/crates/mesh/src/probes.rs"
  printf 'pub fn f(t: Tol) -> f64 { t.eps() }\n' >> "$1/crates/clean/src/lib.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "carries no marker" plant_unmarked
  gate_selftest_case "carries no marker" plant_raw_field
  gate_selftest_case "carries no marker" plant_band_edge
  gate_selftest_case "never reads ε for sizing" plant_sizing
  gate_selftest_case "is not a class" plant_unknown_class
  gate_selftest_case "ε reads marked seam" plant_second_seam
  gate_selftest_case "ε reads marked seam" plant_no_seam
  gate_selftest_case "covers no ε read" plant_stale
  gate_selftest_passes "a marked read" plant_marked
  gate_selftest_passes "a read marked on its own line" plant_marked_on_its_line
  gate_selftest_passes "a comment, a string, a test module, a mounted file, a rows file and another crate" plant_not_sites
  printf '%s selftest OK: passes a clean fixture, a marked read (above it or on its line), and reads in comments, strings, test modules, mounted and rows files and other crates; fires on an unmarked read (an Eps operation, the raw field, a band edge), a sizing class, an unknown class, a second seam or none, and a stale marker\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
