#!/usr/bin/env bash
# kept-results-are-charged.sh — a cell that keeps a result in a covered
# crate hands it out with what it cost, or says why it need not, in a
# marker at its definition: `// kept-result: CLASS — REASON`. ONE home; ci.yml's
# `lint` job runs every gate in this directory.
#
# THE RULE (`docs/DESIGN.md` `[failure]`, "Work is counted where it is
# done"). What a question's work comes to turns on the question alone, so a
# result kept from before is charged in it as if it were worked out there.
# `geom_core::work`'s `Held`, `OnceHere` and `OnceShared` do that, and the
# count is right only if every store goes through one of them. A store that
# does not makes a question cheaper the second time, and shows nowhere else.
#
# WHAT IS A SITE. In the non-test source of COVERED: a standard cell that is
# filled once, named with its type (`OnceCell<`, `OnceLock<`, `LazyCell<`,
# `LazyLock<`) or made in a `let`; and a `static` whose type holds one of
# those, a `RefCell`, a `Mutex` or an `RwLock` (a `thread_local!`'s among
# them). A site passes where `Held<` or `memo::Memo<` stands in its type,
# since what those hand out is charged.
#
# WHAT IS TEST CODE is work-bound-says-what-it-is.sh's rule: an item under
# `#[cfg(test)]`, a file that such a `mod` mounts, and a file named
# `*_rows.rs`, `*_fuzz.rs` or `test_support*`.
#
# BLIND SPOTS, stated as this gate's own: a map or a list that keeps results
# and is passed by `&mut`, or stands in a `RefCell` field (a walk's own
# memos do, and live inside one question); a `static` or a field whose type
# is an alias; an initializer that is not in a `let`; whether the class is
# the right one (review holds that); and every crate that COVERED does not
# name.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
COVERED="geom-core geom geom-brep sweep topo"
CLASSES_RE='^(free|charged|inside|instrument)$'

# What someone who has never heard of this gate reads, so it stands by
# itself.
help_text() {
  cat <<'TXT'
Each cell above keeps a result and hands it out again, and a question that reads it must be charged what it cost, as if it were worked out there (docs/DESIGN.md [failure], "Work is counted where it is done"). Use a cell that charges, from geom_core::work:
  OnceHere, OnceShared   in place of OnceCell and OnceLock, for a cell that lives and dies inside one operation
  Held::of               for a result that outlives its operation, known by what it was worked out from
If it needs neither, say so on the line above it (below any `#[…]`), in one of four words, with the reason:
  free        working it out counts nothing: no interval arithmetic, no test against the tolerance, no search
  charged     it is charged another way; say which
  inside      it never outlives the question that filled it
  instrument  a test or a report reads it, and no question does
For example:
  // kept-result: free — a digest, which counts nothing
  content: OnceLock<u128>,
TXT
}

gate() {
  gate_require_crate_sources
  local crate
  for crate in $COVERED; do
    if [ ! -d "crates/$crate/src" ]; then
      gate_error "$(gate_name): crates/$crate/src is not under $PWD, and this gate says that it covers it — if the crate moved, move its name in COVERED"
      exit 1
    fi
  done
  local sites=$GATE_VIEW_FILE.kept-sites lines=$GATE_VIEW_FILE.kept-lines files=$GATE_VIEW_FILE.kept-files
  local total
  if ! total=$(COVERED="$COVERED" python3 - "$sites" "$lines" "$files" <<'PY'
import os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402
import site_scan  # noqa: E402

COVERED = tuple(f"crates/{c}/src/" for c in os.environ["COVERED"].split())
ONCE = r"(?:OnceCell|OnceLock|LazyCell|LazyLock)"
TYPED = re.compile(r"\b(" + ONCE + r")\s*<")
LET = re.compile(r"\blet\b[^=;]*=[^;{]*?\b(" + ONCE + r")::(?:new|from|default)\b")
STATIC = re.compile(r"\bstatic\s+(\w+)\s*:\s*([^=;]*(?:\[[^\]]*\][^=;]*)?)=")
SHARED = re.compile(r"\b(?:RefCell|Mutex|RwLock|" + ONCE + r")\s*<")
CHARGED = re.compile(r"\bHeld\s*<|\bMemo\s*<")
CFG_TEST = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*")


def test_items(text):
    """Where each item under `#[cfg(test)]` starts and ends."""
    spans = []
    for m in CFG_TEST.finditer(text):
        at, depth = m.end(), 0
        while at < len(text):
            c = text[at]
            if c in "([":
                depth += 1
            elif c in ")]":
                depth -= 1
            elif c in ";," and depth == 0:
                break
            elif c == "{" and depth == 0:
                at = rust_strip.matching(text, at)
                break
            at += 1
        spans.append((m.start(), at))
    return spans


def angled(text, at):
    """The end of the `<..>` that opens at `at`."""
    depth = 0
    while at < len(text):
        if text[at] == "<":
            depth += 1
        elif text[at] == ">" and text[at - 1] not in "-=":
            depth -= 1
            if depth == 0:
                return at
        at += 1
    return at


def sites(text):
    """The line, the word, its ordinal on the line and what it is."""
    tests = test_items(text)
    in_test = lambda at: any(a <= at <= b for a, b in tests)
    found, inside = {}, []
    for m in STATIC.finditer(text):
        inside.append((m.start(), m.end()))
        if SHARED.search(m.group(2)) and not CHARGED.search(m.group(2)):
            found[m.start(1)] = (m.group(1), "static " + m.group(1))
    for m in TYPED.finditer(text):
        end = angled(text, m.end() - 1)
        if any(a <= m.start() < b for a, b in inside) or CHARGED.search(text[m.start():end]):
            continue
        # The outermost cell of one type is the site.
        if any(a < m.start() < angled(text, a) for a in found if found[a][1] == "typed"):
            continue
        found[m.start(1)] = (m.group(1), "typed")
    for m in LET.finditer(text):
        found.setdefault(m.start(1), (m.group(1), "let"))
    for at, (word, kind) in sorted(found.items()):
        if in_test(at):
            continue
        row = text.rfind("\n", 0, at) + 1
        ordinal = len(re.findall(r"(?<!\w)" + word + r"(?!\w)", text[row:at + len(word)]))
        yield text.count("\n", 0, at) + 1, word, ordinal, kind


site_scan.scan(sys.argv[1:4], "crates/*/src/**/*.rs", sites, lambda path, _: not path.startswith(COVERED))
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  local marked status=0
  marked=$(python3 -I "$MARKERS" kept-result "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | OK="$CLASSES_RE" awk -F'\t' '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // kept-result: CLASS — REASON)"; next }
    # path, the kind, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($4 == "-") print "UNMARKED " $3 ": " $2
      else if ($4 !~ ENVIRON["OK"]) print "CLASS " $3 ": `" $4 "` is not one of the four"
      else if ($5 ~ /^[ \t]*$/) print "CLASS " $3 ": " $4 " with no reason"
    }' | sort) \
    || gate_reader_died_refusal "the verdict reader (awk)" "$?"
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    help_text
    gate_error "$(gate_name): a cell keeps a result and charges nobody for it (above, with what to use)"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    help_text
    gate_error "$(gate_name): a kept-result marker has a class that is not one of the four, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "$(gate_name): a kept-result marker stands on no cell (above): it goes with the cell that it was about, or right above it, below any attribute"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  GATE_SCAN_FILES=$(grep -c . "$files")
  gate_ok "each of the $total cells in $COVERED that keep a result outside geom_core::work's says why it charges nothing"
}

# --- self-test ---------------------------------------------------------

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  local c
  for c in $COVERED; do
    mkdir -p "$1/crates/$c/src"
    printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/$c/src/lib.rs"
  done
}

# plant CRATE TEXT TREE — TEXT (a printf format) at the end of a crate.
plant() { printf "$2"'\n' >> "$3/crates/$1/src/lib.rs"; }

# Each spelling that the header says is a site, unmarked.
SPELLINGS=(
  'struct S { a: OnceCell<f64> }'
  'struct S { a: std::sync::OnceLock<Vec<f64>> }'
  'struct S(Vec<core::cell::OnceCell<f64>>);'
  'struct S { a: LazyCell<f64> }'
  'fn f() {\n    let a = OnceCell::new();\n}'
  'fn f() {\n    let (a, b) = (core::cell::OnceCell::new(), 3);\n}'
  'fn f() {\n    let a = LazyCell::new(|| g());\n}'
  'static A: Mutex<Vec<f64>> = Mutex::new(Vec::new());'
  'static A: std::sync::OnceLock<f64> = std::sync::OnceLock::new();'
  'thread_local! {\n    static A: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };\n}'
  'type A = Arc<OnceLock<f64>>;'
)

plant_near_misses() {
  plant geom '// a: OnceCell<f64>\nuse std::cell::OnceCell;\nstruct S { a: OnceCell<Held<f64>>, b: OnceLock<\n    Held<Vec<f64>>,\n>, c: OnceHere<f64> }\nfn g() -> S { S { a: OnceCell::new(), b: OnceLock::new(), c: OnceHere::new() } }\nthread_local! {\n    static M: RefCell<crate::memo::Memo<u8, f64>> = RefCell::new(crate::memo::Memo::new());\n    static N: Cell<u64> = const { Cell::new(0) };\n}\nstatic K: u64 = 3;\n#[cfg(test)]\nstatic T: Mutex<u8> = Mutex::new(0);\n#[cfg(test)]\nmod tests {\n    struct S { a: OnceCell<f64> }\n}' "$1"
  printf 'struct S { a: OnceCell<f64> }\n' > "$1/crates/geom/src/net_rows.rs"
  plant clean 'struct S { a: OnceCell<f64> }' "$1"
}

plant_marked() {
  plant geom 'struct S {\n    /// Doc.\n    // kept-result: free — a digest\n    a: OnceCell<u128>,\n    b: OnceLock<f64>, // kept-result: charged — by its record\n}\nfn f() {\n    // kept-result: inside — read by the loop below alone\n    let a = OnceCell::new();\n}\nthread_local! {\n    // kept-result: instrument — a row reads it\n    static A: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };\n}' "$1"
}

plant_crate_gone() { rm -rf "$1/crates/sweep"; }

gate_selftest() {
  local s
  gate_selftest_clean
  for s in "${SPELLINGS[@]}"; do
    gate_selftest_case --also "UNMARKED crates/geom/src/lib.rs:" "charges nobody for it" plant geom "$s"
  done
  for s in $COVERED; do
    gate_selftest_case --also "crates/$s/src/lib.rs:2" "charges nobody for it" plant "$s" 'struct S { a: OnceCell<f64> }'
  done
  gate_selftest_case --also "\`local\` is not one of the four" "a class that is not one of the four" plant geom 'struct S {\n    // kept-result: local — no such class\n    a: OnceCell<f64>,\n}'
  gate_selftest_case "free with no reason" plant geom 'struct S {\n    // kept-result: free\n    a: OnceCell<f64>,\n}'
  gate_selftest_case "not // kept-result: CLASS" plant geom 'struct S {\n    // kept-result: free, it counts nothing\n    a: OnceCell<f64>,\n}'
  gate_selftest_case "stands on no cell" plant geom '// kept-result: free — nothing\nfn f() {}'
  gate_selftest_case "crates/sweep/src is not under" plant_crate_gone
  gate_selftest_passes "a marked cell of each class" plant_marked
  gate_selftest_passes "cells that charge, an import, an initializer, a counter, test code and a crate that is not covered" plant_near_misses
  printf '%s selftest OK: fires on each of %d spellings of an unmarked cell, in each covered crate, on an unknown class, no reason, a marker that does not parse or stands on nothing, and on a covered crate that is not there; passes the marked and the near misses\n' "$(gate_name)" "${#SPELLINGS[@]}"
}

gate_parse_args "$@"
gate_main
