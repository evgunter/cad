#!/usr/bin/env bash
# work-bound-says-what-it-is.sh — every integer constant in a covered
# crate says what happens when it is spent, in a marker at its
# definition: `// work-bound: CLASS — REASON`. ONE home; ci.yml's `lint`
# job runs every gate in this directory.
#
# THE RULE (`docs/DESIGN.md` `[failure]`, "A cap decides whether there is
# an answer, never which"). A bound on work may refuse, or it may pick
# what is built, and a factor may scale the first and never the second.
# Which of the two a number is cannot be seen from the number, and a
# reader who guesses wrong turns a bound on work into a choice of
# geometry. So whoever writes the constant says.
#
# THE CLASSES are in `help_text` below, which the gate prints. A constant
# typed `Cap` is marked as the rest are: some of those pick a construction.
#
# WHAT IS A SITE. In the non-test source of COVERED: a `const` or a
# `static` of an integer type, `NonZero` of one, an array or a slice of
# integers, nested or not, `Cap` or `Budget`, wherever it is declared (a
# module, an `impl`, a fn). And `for _ in A..N` with N a number written
# out, which is a bound with no name: no marker answers for it, it has to
# be a constant. The subject is the constant and not the loop, since most
# bounds reach their loop as an argument.
#
# WHAT IS TEST CODE: an item under `#[cfg(test)]` of any kind, a file that
# such a `mod` mounts, and a file named `*_rows.rs`, `*_fuzz.rs` or
# `test_support*`. What is compiled for tests and for something else, as
# `#[cfg(any(test, feature = "…"))]` is, is read as production code.
#
# BLIND SPOTS, stated as this gate's own: whether the class is the right
# one (review holds that); a number computed from data, or handed in by
# a caller; a field of a struct constant (`SymBudget`); an `f64` floor
# (`INVERT_FLOOR`); a number written out anywhere but as the end of a
# `for _` range (a comparison, `take(2)`, a constructor's argument); a
# constant whose type is an alias, a tuple, an `Option`, a range or an
# array of `Cap`s; a raw name (`r#N`); the second of two constants on one
# line; a constant that a macro is handed the name of (one that a
# `macro_rules!` body names itself is read); and every crate that COVERED
# does not name.
#
# WHAT IS STILL TO MOVE. A `cap` whose type is an integer has no name a
# refusal can carry (`geom_core::work::Cap`). The green line counts them
# by crate, and
#   grep -rnA1 '// work-bound: cap ' crates/CRATE/src
# lists them, those already typed `Cap` among them.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
COVERED="geom-core geom geom-brep sweep topo"
CLASSES_RE='^(cap|construction|floor|unspendable|unsettled)$'

# What someone who has never heard of this gate reads, so it stands by
# itself.
help_text() {
  cat <<'TXT'
Each site above is a whole number in a crate where every one says what happens when it is spent: when a loop has used that many steps, pieces or tries. If yours bounds no loop at all (a table's size, a version, a degree), the answer is `unspendable`, as in the example. Write it on the line above the `const` (below any `#[…]`), in one of five words, with the reason:
  cap           the question is refused or left open; say how that is told
  construction  another value, route or representative is taken; say which
  floor         more work would change nothing
  unspendable   it cannot be: it always runs in full (say what turns on the number, if anything does), another bound ends the loop first (name it), or it bounds no loop
  unsettled     you read it and cannot tell; name the open work/<program>/<row> that asks
If it is two of these, split it where that moves no value. Where it cannot be split and one of the two is `construction`, it is `construction`, and the reason says the other half.
For example:
  // work-bound: unspendable — no loop: a degree
  const MAX_DEGREE: usize = 8;
Why: a factor may scale a `cap`, so that whoever calls the kernel can allow more work (today the offset fit alone takes one). No factor may reach any of the others: another number there would build something else, or change nothing (docs/DESIGN.md [failure]).
TXT
}

gate() {
  gate_require_crate_sources
  gate_require_rows
  local crate
  for crate in $COVERED; do
    if [ ! -d "crates/$crate/src" ]; then
      gate_error "$(gate_name): crates/$crate/src is not under $PWD, and this gate says that it covers it — if the crate moved, move its name in COVERED"
      exit 1
    fi
  done
  local sites=$GATE_VIEW_FILE.bound-sites lines=$GATE_VIEW_FILE.bound-lines files=$GATE_VIEW_FILE.bound-files
  local total
  if ! total=$(COVERED="$COVERED" python3 - "$sites" "$lines" "$files" <<'PY'
import os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402
import site_scan  # noqa: E402

COVERED = tuple(f"crates/{c}/src/" for c in os.environ["COVERED"].split())
INT = r"(?:[iu](?:8|16|32|64|128|size)|(?:\w+::)*NonZero(?:<\w+>|\w+))"
WORK = r"(?:\w+::)*(?:Cap|Budget)"
CONST = re.compile(
    r"\b(?:const|static(?:\s+mut)?)\s+(\w+)\s*:\s*((?:&?\s*(?:'static\s+)?\[\s*)+" + INT
    + r"\s*(?:(?:;[^=;\]]*)?\]\s*)+|" + INT + "|" + WORK + r")\s*=(?!=)")
CFG_TEST = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*")
DIGITS = r"(?:0x[\da-fA-F_]+|\d[\d_]*)(?:[iu](?:8|16|32|64|128|size))?"
NUMBER = r"\(?\s*" + DIGITS + r"(?:\s*(?:<<|[-+*/])\s*" + DIGITS + r")*\s*\)?"
REPEAT = re.compile(r"\bfor\s+_\w*\s+in\s+\(?\s*[^{;]*?\.\.=?\s*" + NUMBER + r"\s*(?:\)[^{;]*)?\{")


def test_items(text):
    """Where each item under `#[cfg(test)]` starts and ends: at its first
    `;` outside brackets, or with the block it opens."""
    spans = []
    for m in CFG_TEST.finditer(text):
        at, depth = m.end(), 0
        while at < len(text):
            c = text[at]
            if c in "([":
                depth += 1
            elif c in ")]":
                depth -= 1
            elif c == ";" and depth == 0:
                break
            elif c == "{" and depth == 0:
                at = rust_strip.matching(text, at)
                break
            at += 1
        spans.append((m.start(), at))
    return spans


def sites(text):
    """The line, the name and the kind of each site."""
    tests = test_items(text)
    in_test = lambda m: any(a <= m.start() <= b for a, b in tests)
    for m in CONST.finditer(text):
        # A const generic's default is a parameter and no constant.
        if text[:m.start()].rstrip()[-1:] in ("<", ",") or in_test(m):
            continue
        name, row = m.group(1), text.rfind("\n", 0, m.start(1)) + 1
        ordinal = len(re.findall(r"(?<!\w)" + re.escape(name) + r"(?!\w)", text[row:m.end(1)]))
        kind = "typed" if re.fullmatch(WORK, m.group(2)) else "integer"
        yield text.count("\n", 0, m.start(1)) + 1, name, ordinal, name, kind
    for m in REPEAT.finditer(text):
        if in_test(m):
            continue
        row = text.rfind("\n", 0, m.start()) + 1
        ordinal = len(re.findall(r"(?<!\w)for(?!\w)", text[row:m.start() + 3]))
        yield text.count("\n", 0, m.start()) + 1, "for", ordinal, " ".join(m.group(0)[:-1].split()), "repeat"


site_scan.scan(sys.argv[1:4], "crates/*/src/**/*.rs", sites, lambda path, _: not path.startswith(COVERED))
PY
  ); then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  local marked status=0
  marked=$(python3 -I "$MARKERS" work-bound "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | OK="$CLASSES_RE" CITE="$GATE_ROW_CITATION_ERE" awk -F'\t' '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // work-bound: CLASS — REASON)"; next }
    # path, the name, the kind, FILE:LINE, CLASS, REASON
    NF >= 5 {
      if ($3 == "repeat") print "REPEAT " $4 ": " $2
      else if ($5 == "-") print "UNMARKED " $4 ": " $2
      else if ($5 !~ ENVIRON["OK"]) print "CLASS " $4 ": `" $5 "` is not one of the five"
      else if ($6 ~ /^[ \t]*$/) print "CLASS " $4 ": " $5 " with no reason"
      else if ($5 == "unsettled") {
        if (match($6, ENVIRON["CITE"])) {
          n = split($4, at, ":")
          print "CITE\t" at[1] "\t" at[n] "\t" substr($6, RSTART, RLENGTH) "\tstrict"
        } else print "CLASS " $4 ": unsettled, and its reason names no work/<program>/<row>"
      }
      else if ($5 == "cap" && $3 == "integer") { split($1, p, "/"); print "TOMOVE " p[2] }
    }' | sort) \
    || gate_reader_died_refusal "the verdict reader (awk)" "$?"
  local failed=0 rows
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    help_text
    gate_error "$(gate_name): an integer constant does not say what happens when it is spent (above, with how to say it)"
    failed=1
  fi
  if grep -q '^REPEAT ' <<<"$verdicts"; then
    grep '^REPEAT ' <<<"$verdicts"
    help_text
    gate_error "$(gate_name): a loop repeats a bare number of times (above) — give the number a name, a \`const\`, and mark that as above"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    help_text
    gate_error "$(gate_name): a work-bound marker has a class that is not one of the five, no reason, no row where it is unsettled, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "$(gate_name): a work-bound marker stands on no integer constant (above): it goes with the constant that it was about, or right above it, below any attribute"
    failed=1
  fi
  rows=$(sed -n 's/^CITE\t//p' <<<"$verdicts" | gate_row_faults "give the constant the class that the row settled on, or point it at the open row that asks")
  if [ -n "$rows" ]; then
    printf '%s\n' "$rows"
    gate_error "$(gate_name): an unsettled constant names a row that is closed, moved, missing or no open item (above)"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  GATE_SCAN_FILES=$(grep -c . "$files")
  local left=""
  for crate in $COVERED; do
    left="$left${left:+, }$crate $(grep -c "^TOMOVE $crate\$" <<<"$verdicts" || true)"
  done
  gate_ok "each of $total integer constants in $COVERED says what happens when it is spent; marked \`cap\` and still a bare integer: $left"
}

# --- self-test ---------------------------------------------------------

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  local c
  for c in $COVERED; do
    mkdir -p "$1/crates/$c/src"
    printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/$c/src/lib.rs"
  done
  mkdir -p "$1/work/live"
  printf -- '---\nid: owner\nkind: issue\ntitle: t\nstatus: open\nopened: 2026-10-30\n---\n' > "$1/work/live/owner.md"
  printf -- '---\nid: gone\nkind: issue\ntitle: t\nstatus: closed\nopened: 2026-10-30\nclosed: 2026-10-30\n---\n' > "$1/work/live/gone.md"
}

# plant CRATE TEXT TREE — TEXT (a printf format) at the end of a crate.
plant() { printf "$2"'\n' >> "$3/crates/$1/src/lib.rs"; }

# Each spelling of a constant that the header says is a site, unmarked.
SPELLINGS=(
  'const N: usize = 8;'
  'pub(crate) const N: u32 = 1 << 4;'
  'pub const N: i64 = -8;'
  'const N: core::num::NonZeroU32 = eight();'
  'const N: NonZero<u32> = eight();'
  'const N: [usize; 3] = [1, 2, 3];'
  'const N: &[u32] = &[1, 2, 3];'
  'const N: &'"'"'static [u32] = &[1, 2, 3];'
  'const N: Cap = Cap::new(&OF, 8);'
  'const N: geom_core::work::Cap = geom_core::work::Cap::new(&OF, 8);'
  'const N: Budget = Budget::new(8);'
  'impl S {\n    const N: usize = 8;\n}'
  'fn f() {\n    const N: usize = 8;\n}'
  'const N: usize =\n    8;'
  'static N: usize = 8;'
  'const N: [[usize; 2]; 4] = [[0; 2]; 4];'
)
REPEATS=(
  'fn f() {\n    for _ in 0..64 { g(); }\n}'
  'fn f() {\n    for _ in 0..=8_usize {\n        g();\n    }\n}'
  'fn f() {\n    for _step in 1..64 { g(); }\n}'
  'fn f() {\n    for _ in (0..64).rev() { g(); }\n}'
  'fn f() {\n    for _ in 0..(64) { g(); }\n}'
  'fn f() {\n    for _ in 0..8 * 4 { g(); }\n}'
  'fn f() {\n    for _ in 0..1 << 6 { g(); }\n}'
  'fn f() {\n    for _ in 0..0x40 { g(); }\n}'
)

plant_near_misses() {
  plant geom '// const A: usize = 8;\npub const S: &str = "const B: usize = 8;";\nconst F: f64 = 0.5;\nconst P: Counted = Counted { name: "p", unit: "q" };\ntrait T { const C: usize; }\nstruct D<const E: usize = 3>;\nfn g<T, const H: usize>(n: usize) {\n    for _ in 0..n { h(); }\n    for i in 0..3 { k(i); }\n}\n/// work-bound: said in prose\nfn m() {}\n#[cfg(test)]\npub(crate) const K: usize = 8;\n#[cfg(test)]\nfn t(n: [u8; 2]) {\n    const I: usize = 8;\n    for _ in 0..64 { g(); }\n}\n#[cfg(test)]\n#[allow(dead_code)]\nimpl S { const L: usize = 8; }\n#[cfg(test)]\nmod tests {\n    const J: usize = 8;\n    fn t() { for _ in 0..64 { g(); } }\n}' "$1"
  printf 'const N: usize = 8;\n' > "$1/crates/geom/src/net_rows.rs"
  printf 'const N: usize = 8;\n' > "$1/crates/geom/src/net_probe.rs"
  printf '#[cfg(test)]\n#[allow(dead_code)]\n#[path = "net_probe.rs"]\nmod probe;\n' > "$1/crates/geom/src/net.rs"
  plant clean 'const N: usize = 8;\nfn f() { for _ in 0..64 { g(); } }' "$1"
}

plant_marked() {
  plant geom '// work-bound: cap — refuses with its own name\nconst A: usize = 8;\n/// Doc.\n#[allow(dead_code)]\n// work-bound: construction — the last iterate is what is built\npub const B: Cap = Cap::new(&OF, 8);\nconst C: u32 = 9; // work-bound: unspendable — a degree\n// work-bound: floor — past the resolution of an f64\nconst D: [usize; 2] = [1, 2];\n// work-bound: unsettled — whether it can be met, work/live/owner.md\nconst E: usize = 8;\nfn f() { for _ in 0..A { g(); } }' "$1"
}

# What stands after a test item is read.
plant_after_a_test_item() { plant geom '#[cfg(test)]\nfn t() { g(); }\nconst N: usize = 8;' "$1"; }

# What stands before a test module's mount in its file and spells another
# mount of the same name: a comment, the production twin, an inner module's.
MOUNTS_BEFORE=(
  '// #[path = "real.rs"] mod probe;'
  '#[cfg(not(test))]\n#[path = "real.rs"]\nmod probe;'
  'mod inner {\n    #[path = "real.rs"]\n    mod probe;\n}'
)
plant_mounted_twice() {
  printf 'const N: usize = 8;\n' > "$2/crates/geom/src/real.rs"
  printf 'const N: usize = 8;\n' > "$2/crates/geom/src/net_probe.rs"
  printf "$1"'\n#[cfg(test)]\n#[path = "net_probe.rs"]\nmod probe;\n' > "$2/crates/geom/src/net.rs"
}

# Two bare caps, a typed one, and one of another class, in one crate.
plant_caps() { plant geom '// work-bound: cap — refuses\nconst A: usize = 8;\n// work-bound: cap — refuses\nconst B: u32 = 8;\n// work-bound: cap — refuses\nconst C: Cap = Cap::new(&OF, 8);\n// work-bound: floor — no more\nconst D: usize = 8;' "$1"; }

# The green line's count of what is still to move.
selftest_caps_counted() {
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  plant_caps "$tmp"
  out=$("$0" --root "$tmp" 2>&1) || true
  rm -rf "$tmp"
  if ! grep -qF 'still a bare integer: geom-core 0, geom 2, geom-brep 0, sweep 0, topo 0' <<<"$out"; then
    printf 'SELFTEST FAILED: %s does not count the two bare caps of three\n%s\n' "$(gate_name)" "$out" >&2
    exit 1
  fi
}

plant_plan() {
  printf 'The plan.\n' > "$1/work/live/plan.md"
  plant geom '// work-bound: unsettled — work/live/plan\nconst N: usize = 8;' "$1"
}
plant_dead_index() {
  ln -s nowhere "$1/work/live/zz.md"
  plant geom '// work-bound: unsettled — work/live/owner\nconst N: usize = 8;' "$1"
}

plant_crate_gone() { rm -rf "$1/crates/sweep"; }
plant_no_rows() { rm -rf "$1/work"; }

gate_selftest() {
  local s
  gate_selftest_clean
  for s in "${SPELLINGS[@]}"; do
    gate_selftest_case --also "crates/geom/src/lib.rs:" "does not say what happens when it is spent" plant geom "$s"
  done
  for s in $COVERED; do
    gate_selftest_case --also "crates/$s/src/lib.rs:2: N" "does not say what happens when it is spent" plant "$s" 'const N: usize = 8;'
  done
  for s in "${REPEATS[@]}"; do
    gate_selftest_case --also "REPEAT crates/geom/src/lib.rs:3" "repeats a bare number of times" plant geom "$s"
  done
  gate_selftest_case "repeats a bare number of times" plant geom 'fn f() {\n    // work-bound: cap — a marker does not name it\n    for _ in 0..64 { g(); }\n}'
  gate_selftest_case --also "\`limit\` is not one of the five" "a class that is not one of the five" plant geom '// work-bound: limit — no such class\nconst N: usize = 8;'
  gate_selftest_case "cap with no reason" plant geom '// work-bound: cap\nconst N: usize = 8;'
  gate_selftest_case "not // work-bound: CLASS" plant geom '// work-bound: cap, it refuses\nconst N: usize = 8;'
  gate_selftest_case "stands on no integer constant" plant geom '// work-bound: cap — refuses\nfn f() {}'
  gate_selftest_case --also "lib.rs:4: M" "does not say what happens when it is spent" plant geom '// work-bound: cap — refuses\nconst N: usize = 8;\nconst M: usize = 8;'
  gate_selftest_case "names no work/<program>/<row>" plant geom '// work-bound: unsettled — I cannot tell\nconst N: usize = 8;'
  gate_selftest_case --also "lib.rs:3: cites work/live/gone" "that row is closed" plant geom '// work-bound: unsettled — work/live/gone\nconst N: usize = 8;'
  gate_selftest_case "does not exist under work/" plant geom '// work-bound: unsettled — work/live/nowhere\nconst N: usize = 8;'
  gate_selftest_case "that row moved to work/live/owner.md" plant geom '// work-bound: unsettled — work/other/owner\nconst N: usize = 8;'
  gate_selftest_case "that is not an open item" plant_plan
  gate_selftest_case "the work/ row index (awk) exited" plant_dead_index
  gate_selftest_case --also "lib.rs:4: N" "does not say what happens when it is spent" plant_after_a_test_item
  for s in "${MOUNTS_BEFORE[@]}"; do
    gate_selftest_case --also "crates/geom/src/real.rs:1: N" "does not say what happens when it is spent" plant_mounted_twice "$s"
  done
  selftest_caps_counted
  gate_selftest_case "crates/sweep/src is not under" plant_crate_gone
  gate_selftest_case "no work/<program>/<id>.md" plant_no_rows
  gate_selftest_passes "a marked constant of each class, below an attribute, on the constant's own line, and a loop to a named one" plant_marked
  gate_selftest_passes "comments, strings, a float, a struct constant, a trait's undefined one, const generics, a loop over data or to a variable, prose, test code and a crate that is not covered" plant_near_misses
  printf '%s selftest OK: fires on each of %d spellings of an unmarked constant and %d of a loop to a bare number (one with a marker among them), in each covered crate, on an unknown class, no reason, a marker that does not parse or stands on nothing, a second constant under one marker, an unsettled one with no row or a closed, missing or moved one or a plan, a row index that died, a production file mounted under the name of a test module, and on a covered crate or a work/ that is not there; counts the bare caps; passes the marked and the near misses\n' "$(gate_name)" "${#SPELLINGS[@]}" "$((${#REPEATS[@]} + 1))"
}

gate_parse_args "$@"
gate_main
