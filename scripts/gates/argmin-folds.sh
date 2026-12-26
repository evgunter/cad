#!/usr/bin/env bash
# argmin-folds.sh — a minimum over decided comparisons is read through
# its one door, `geom_core::ladder::argmin_decided`; every hand-rolled
# fold that keeps an incumbent across a decided reading carries a marker
# at its incumbent's `let mut`, `// argmin-fold: CLASS — WHY`, with the
# reason it is not the door's question (the census rule,
# `scripts/gates/README.md`). ONE home; ci.yml's `lint` job runs every
# gate in this directory.
#
# THE RULE (`work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`).
# An argmin whose comparison is a decided reading (a margin through
# `decide`, `prove`, `sign_within` or a band) asks what a tie and an
# undecided pair leave of the minimum. The door answers once: the set
# rule (a candidate drops out only where another is decided nearer than
# it), the ending by what the caller is free of (`FreeOf`), and the
# recording. A fold that keeps an incumbent answers it again, its own
# way, and the answer depends on the candidates' order. This gate is a
# backstop for the door: a new fold with no marker fails, and a marker
# whose fold went away is stale and fails. The marker is read by
# `site_markers.py`: on the `let mut` line or above it in the same
# statement, the nearest one wins.
#
# THE CLASSES. Each marker names one; the class says why the site is not
# the door's question.
#   nearest-unique  a nearest certified against EVERY other candidate, a
#                   tie with it a refusal of its own kind and an undecided
#                   pair with it the site's in-band refusal
#                   (`ray_walk::Crossings::closest`'s graze), where the
#                   set rule reads every pair and ends on a tie or an
#                   undecided pair between two candidates both beaten
#   cluster         the least cluster of spans, where a tie joins the
#                   cluster rather than contesting the minimum
#                   (`ray_walk::Crossings::first_count`)
#   refusal-only    a best kept only to say which refusal a search
#                   reports, every definite answer certified elsewhere
#                   (the marker cites the step)
#   lex-total       a minimum under a strict total order on what the fold
#                   reads (no two candidates tie, every undecided read
#                   escalates), so its n − 1 reads find the door's answer;
#                   the door's strict-total-order mode is its home once a
#                   second site has that premise (the argmin row)
#   pair            two candidates read by one decided comparison, its
#                   tie and its undecided reading each the site's own
#                   refusal: an argmin of two is that comparison
#   recompute       one value re-read and replaced by a recomputation of
#                   itself; no two candidates compared (the fold's shape,
#                   with no minimum in it)
#
# WHAT IS A FOLD (a heuristic; its blind spots below). In a production
# function, a binding declared `let mut NAME` that is reassigned
# (`NAME = …`, or `NAME.0 = …`, not `==`) within six lines after a
# decided call (`decide(`, `decide_reported(`, `decide_magnitude(`,
# `decide_reaching_signed(`, `prove(`, `one_sided(`, `prove_one_sided(`,
# `sign_within(`, `nearest_sign(`,
# `along_sign(`, the named deciding helper `lex_less(`, and every local
# closure of the function whose own text makes one of these calls,
# `let cmp = |a, b| decide(..)`, a closure over such a closure counting
# too) whose
# argument text names NAME, or what an `Option` incumbent is read
# through (the bindings of `Some(..) = NAME` and of a `match NAME`'s
# `Some(..)` arms): the fold compares a candidate against its
# incumbent. ALSO, by name alone: a `let mut` binding named best, least,
# nearest, closest, incumbent, winner or min, in a function holding a
# loop and a decided call. The site is the binding's `let mut`.
#
# BLIND SPOTS, stated as this gate's own: a fold whose comparison is
# a helper's that the list above does not name (a fn, not a local
# closure), and whose binding has none of the names above; a fold over
# `.min_by`/`.fold` with a decided closure; an incumbent reassigned more than six lines
# after its comparison; a call through a path or a macro. A new marker,
# or a class changed within one, passes here; the marker is in the
# diff, and review is where it is held.
#
# WHAT IS READ: every `crates/*/src/**/*.rs`, comments and literals out,
# `#[cfg(test)]` modules out, files declared test-only by a
# `#[cfg(test)] mod NAME;` (with their directory) out, and `_rows.rs`,
# `_fuzz.rs` and `test_support*` files out. The door's own file
# (`crates/geom-core/src/ladder.rs`) is exempt.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CLASSES_RE='^(nearest-unique|cluster|refusal-only|pair|lex-total|recompute)$'

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.fold-sites lines=$GATE_VIEW_FILE.fold-lines files=$GATE_VIEW_FILE.fold-files
  local total
  if ! total=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
EXEMPT = {"crates/geom-core/src/ladder.rs"}
TEST_NAME = re.compile(r"(?:_rows|_fuzz)\.rs$|^test_support")
# The decided calls, and the named helpers that decide (a helper's own
# decide is in another function, out of this gate's sight).
DECIDED = re.compile(r"\b(?:decide|decide_reported|decide_magnitude|decide_reaching_signed|prove|one_sided|prove_one_sided|sign_within|nearest_sign|along_sign|lex_less)\s*\(")
NAMES = {"best", "least", "nearest", "closest", "incumbent", "winner", "min"}
LOOP = re.compile(r"\b(?:for|while|loop)\b")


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


FN = re.compile(r"\bfn\s+(\w+)[^{;]*\{")


def functions(text):
    """(name, body, where) of every fn with a body, innermost bodies
    counted in their own fn and not again in the outer. `where` maps an
    offset in the body back to one in `text`."""
    spans = []
    for m in FN.finditer(text):
        open_at = m.end() - 1
        spans.append((m.group(1), open_at, matching(text, open_at)))
    out = []
    for name, a, b in spans:
        inner = [(x, y) for _, x, y in spans if a < x and y <= b]
        body, at, pieces, length = [], a, [], 0
        for x, y in sorted(inner):
            if x < at:
                continue
            body.append(text[at:x])
            pieces.append((length, at))
            length += x - at
            at = y + 1
        body.append(text[at:b + 1])
        pieces.append((length, at))

        def where(offset, pieces=pieces):
            start, origin = [p for p in pieces if p[0] <= offset][-1]
            return origin + offset - start

        out.append((name, "".join(body), where))
    return out


CLOSURE = re.compile(r"\blet\s+(\w+)\s*(?::[^=]*)?=\s*(?:move\s*)?\|")


def statement_end(text, at):
    """The index of the `;` ending the statement that starts at `at`, at
    depth zero in braces, parentheses and brackets."""
    depth = 0
    for i in range(at, len(text)):
        c = text[i]
        if c in "({[":
            depth += 1
        elif c in ")}]":
            depth -= 1
        elif c == ";" and depth == 0:
            return i
    return len(text)


def deciding(body):
    """The decided calls in `body`: the list above, and every local
    closure whose own text makes one (`let cmp = |a, b| decide(..)`),
    taken to a fixpoint, so a closure over a closure counts."""
    names = set()
    while True:
        extra = "|".join(re.escape(n) for n in sorted(names))
        pattern = re.compile(DECIDED.pattern[:-len(r")\s*\(")] + ("|" + extra if extra else "") + r")\s*\(")
        grown = set(names)
        for m in CLOSURE.finditer(body):
            if pattern.search(body[m.end():statement_end(body, m.end())]):
                grown.add(m.group(1))
        if grown == names:
            return pattern
        names = grown


def aliases(body, name):
    """`name` and what an `Option` incumbent is read through: the
    bindings of `Some(..) = name` (`if let`, `let .. else`, `while let`)
    and of `Some(..) =>` arms of a `match name`."""
    out = {name}
    for m in re.finditer(r"Some\(([^=;{}]*?)\)\s*=\s*&?\s*(?:mut\s+)?" + re.escape(name) + r"\b", body):
        out.update(w for w in re.findall(r"\b[a-z_]\w*\b", m.group(1)) if w not in ("mut", "ref", "_"))
    for m in re.finditer(r"\bmatch\s+&?\s*(?:mut\s+)?" + re.escape(name) + r"\b\s*\{", body):
        arms = body[m.end():matching(body, m.end() - 1)]
        for a in re.finditer(r"Some\(([^=;{}]*?)\)\s*(?:if\b[^=]*)?=>", arms):
            out.update(w for w in re.findall(r"\b[a-z_]\w*\b", a.group(1)) if w not in ("mut", "ref", "_"))
    return out


def folds(body):
    """The (offset, name) of each `let mut` in `body` that is a fold."""
    lines = body.split("\n")
    decided = deciding(body)
    found = []
    for m in re.finditer(r"\blet\s+mut\s+(\w+)", body):
        name = m.group(1)
        if name == "_":
            continue
        decl_line = body.count("\n", 0, m.start())
        assign = re.compile(r"(?<![\w.])" + re.escape(name) + r"(?:\.\d+)?\s*=(?!=)")
        uses = re.compile(r"\b(?:" + "|".join(re.escape(a) for a in sorted(aliases(body, name))) + r")\b")
        hit = False
        for i in range(decl_line + 1, len(lines)):
            if not assign.search(lines[i]):
                continue
            window = "\n".join(lines[max(decl_line + 1, i - 6):i + 1])
            for d in decided.finditer(window):
                close = matching_paren(window, d.end() - 1)
                if uses.search(window[d.end():close]):
                    hit = True
                    break
            if hit:
                break
        if not hit and name in NAMES and LOOP.search(body) and decided.search(body):
            hit = True
        if hit:
            found.append((m.start(), name))
    return found


def matching_paren(text, at):
    depth = 0
    for i in range(at, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
    return len(text)


files = sorted(glob.glob("crates/*/src/**/*.rs", recursive=True))
code = {p: strip(open(p, encoding="utf-8").read()) for p in files}
test_only, test_dirs = set(), set()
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
        if (path in EXEMPT or path in test_only or TEST_NAME.search(os.path.basename(path))
                or any(path.startswith(d) for d in test_dirs)):
            continue
        read.append(path)
        text = without_test_mods(code[path])
        rows = text.split("\n")
        for n, row in enumerate(rows, 1):
            if row.strip():
                view.write(f"{path}:{n}:{row}\n")
        for fn, body, where in functions(text):
            for offset, name in folds(body):
                # A site as `site_markers.py` reads it: the file, the line
                # of the incumbent's `let mut`, its name, its ordinal among
                # that name's words on the line, the fn, and the line.
                at = where(offset)
                n = text.count("\n", 0, at) + 1
                row_start = text.rfind("\n", 0, at) + 1
                head_end = at + re.match(r"let\s+mut\s+\w+", text[at:]).end()
                ordinal = len(re.findall(r"(?<![A-Za-z0-9_])" + re.escape(name) + r"(?![A-Za-z0-9_])", text[row_start:head_end]))
                sites.write(f"{path}\t{n}\t{name}\t{ordinal}\t{fn}\t{rows[n - 1].replace(chr(9), ' ')}\n")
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
  marked=$(python3 -I "$MARKERS" argmin-fold "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // argmin-fold: CLASS — WHY)"; next }
    # path, the fn, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($4 == "-") print "UNMARKED " $3 " in " $2
      else if ($4 !~ OK) print "CLASS " $3 ": `" $4 "` is not a class (the header lists them)"
      else if ($5 ~ /^[ \t]*$/) print "CLASS " $3 ": " $4 " with no reason"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a fold keeping an incumbent across a decided reading arrived with no marker (above) — read the minimum through geom_core::ladder::argmin_decided, declaring what it is free of (FreeOf) with its proof; only a fold that is not the door's question is marked '// argmin-fold: CLASS — WHY' at its let mut"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "an argmin-fold marker has a class the header does not list, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "an argmin-fold marker covers no fold (above; the walk up from every site stops before it, or its site is gone): remove it with the fold it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every fold over decided comparisons outside geom_core::ladder is marked with its class ($total in all)"
}

# A fold that keeps its incumbent unless a candidate decides nearer.
plant_fold() {
  printf 'pub fn pick(xs: &[f64]) -> usize {\n    let mut best = 0;\n    for i in 1..xs.len() {\n        if decide("row", Margin::of(xs[i] - xs[best]), band) == Ok(Sign::Negative) {\n            best = i;\n        }\n    }\n    best\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# The same fold under a name the name list does not hold: caught by its
# shape (the incumbent named in the decided call, then reassigned).
plant_renamed_fold() {
  printf 'pub fn pick(xs: &[f64]) -> usize {\n    let mut keep = 0;\n    for i in 1..xs.len() {\n        if decide("row", Margin::of(xs[i] - xs[keep]), band) == Ok(Sign::Negative) {\n            keep = i;\n        }\n    }\n    keep\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A fold through a local deciding closure, its incumbent an `Option`
# read through `if let Some(..)` (the old `first_pair`'s shape).
plant_closure_option_fold() {
  printf 'pub fn pick(xs: &[f64]) -> Option<f64> {\n    let nearer = |a: f64, b: f64| decide("row", Margin::of(a - b), band);\n    let cmp = |a: f64, b: f64| nearer(a, b);\n    let mut cur = None;\n    for &x in xs {\n        if let Some(c) = cur {\n            if cmp(x, c) == Ok(Sign::Negative) {\n                cur = Some(x);\n            }\n        } else {\n            cur = Some(x);\n        }\n    }\n    cur\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() {
  printf 'pub fn pick(xs: &[f64]) -> usize {\n    // argmin-fold: nearest-unique — certified against every other below\n    let mut best = 0;\n    for i in 1..xs.len() {\n        if decide("row", Margin::of(xs[i] - xs[best]), band) == Ok(Sign::Negative) {\n            best = i;\n        }\n    }\n    best\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A recompute: one value re-read, and replaced by a recomputation of
# itself. Under its `recompute` marker it passes.
plant_recompute() {
  printf 'pub fn axis(a: f64, b: f64) -> f64 {\n    let mut k = a;\n    if decide("row", Margin::of(k), band) == Ok(Sign::Zero) {\n        k = b;\n    }\n    k\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_recompute_marked() {
  printf 'pub fn axis(a: f64, b: f64) -> f64 {\n    // argmin-fold: recompute — one value re-read\n    let mut k = a;\n    if decide("row", Margin::of(k), band) == Ok(Sign::Zero) {\n        k = b;\n    }\n    k\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# Past the line: the same function also keeps an incumbent across a
# comparison of two candidates, which the recompute's marker does not
# cover.
plant_recompute_and_fold() {
  printf 'pub fn axis(xs: &[f64], b: f64) -> f64 {\n    // argmin-fold: recompute — one value re-read\n    let mut k = xs[0];\n    if decide("row", Margin::of(k), band) == Ok(Sign::Zero) {\n        k = b;\n    }\n    let mut best = 0;\n    for i in 1..xs.len() {\n        if decide("row", Margin::of(xs[i] - xs[best]), band) == Ok(Sign::Negative) {\n            best = i;\n        }\n    }\n    k + xs[best]\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn pick(xs: &[f64]) -> usize {\n    // argmin-fold: cluster — a fold that went\n    let n = xs.len();\n    n\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_bad_class() {
  printf 'pub fn pick(xs: &[f64]) -> usize {\n    // argmin-fold: incumbent — no such class\n    let mut best = 0;\n    for i in 1..xs.len() {\n        if decide("row", Margin::of(xs[i] - xs[best]), band) == Ok(Sign::Negative) {\n            best = i;\n        }\n    }\n    best\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A comment, a string, a test module, a rows file, the door's own file,
# a plain `f64` minimum and a decided filter that keeps no incumbent are
# not folds.
plant_not_folds() {
  printf '// let mut best = 0; best = decide(best);\npub const S: &str = "let mut best = decide(best)";\n#[cfg(test)]\nmod tests {\n    fn f(xs: &[f64]) -> usize { let mut best = 0; for i in 0..xs.len() { if decide("r", Margin::of(xs[i] - xs[best]), b) == Ok(Sign::Negative) { best = i; } } best }\n}\n' \
    >> "$1/crates/clean/src/lib.rs"
  printf 'pub fn lo(xs: &[f64]) -> usize {\n    let mut best = 0;\n    for i in 1..xs.len() {\n        if xs[i] < xs[best] {\n            best = i;\n        }\n    }\n    best\n}\n' >> "$1/crates/clean/src/lib.rs"
  printf 'pub fn kept(xs: &[f64]) -> Vec<f64> {\n    let mut out = Vec::new();\n    for &x in xs {\n        if decide("row", Margin::of(x), band) == Ok(Sign::Positive) {\n            out.push(x);\n        }\n    }\n    out\n}\n' >> "$1/crates/clean/src/lib.rs"
  printf 'fn f(xs: &[f64]) -> usize { let mut best = 0; for i in 0..xs.len() { if decide("r", Margin::of(xs[i] - xs[best]), b) == Ok(Sign::Negative) { best = i; } } best }\n' > "$1/crates/clean/src/pick_rows.rs"
  mkdir -p "$1/crates/geom-core/src"
  printf 'fn f(xs: &[f64]) -> usize { let mut best = 0; for i in 0..xs.len() { if decide("r", Margin::of(xs[i] - xs[best]), b) == Ok(Sign::Negative) { best = i; } } best }\n' > "$1/crates/geom-core/src/ladder.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "arrived with no marker" plant_fold
  gate_selftest_case "arrived with no marker" plant_renamed_fold
  gate_selftest_case "arrived with no marker" plant_closure_option_fold
  gate_selftest_case "arrived with no marker" plant_recompute
  gate_selftest_case "in axis" plant_recompute_and_fold
  gate_selftest_case "covers no fold" plant_stale
  gate_selftest_case "is not a class" plant_bad_class
  gate_selftest_passes "a marked fold" plant_marked
  gate_selftest_passes "a marked recompute" plant_recompute_marked
  gate_selftest_passes "comments, strings, test modules, rows files, the door's file, a plain minimum and a decided filter" plant_not_folds
  printf '%s selftest OK: passes a clean fixture, a marked fold, a marked recompute, and non-folds (comments, strings, test modules, rows files, the door, a plain minimum, a decided filter); fires on a new fold, a renamed one, one through a local closure over an Option incumbent, an unmarked recompute, a fold beside a marked recompute, a stale marker and an unknown class\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
