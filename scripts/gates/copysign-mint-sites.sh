#!/usr/bin/env bash
# copysign-mint-sites.sh — every production site that mints a
# `copysign` atom outside the symbolic tier carries a marker at its
# site, `// copysign-mint: CLASS — WHY`, saying what the sign it
# transfers is and whether the tier's census was re-asked with it in
# the tree (the census rule, `scripts/gates/README.md`). ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`crates/geom-core/src/sym/manifest.rs`, rule F). The tier
# folds `copysign(Y, X)` to `±|Y|` only where the syntax shows `X`
# manifestly signed, and `copysign` reads a sign BIT: at a real zero of
# `X` the node is no function of the reals. So a site that mints the
# atom is a decision about where its `X` can be zero, and the tier's
# empirical claim — no minted atom stands in a residual the tier is
# asked to decide — is measured on documents
# (`m10_10_evidence_interval`'s `sym12_the_copysign_census_at_the_nominal`),
# not proven. A new site re-asks that census.
#
# WHAT IS A SITE: every `.copysign(` call and every `.unit_sign(` call
# (`Real::unit_sign` is a `copysign` of one and mints the same atom) in
# production code: every `crates/*/src/**/*.rs`, comments and literals
# out, `#[cfg(test)]` modules out, files a `#[cfg(test)] mod NAME;`
# mounts (with their directory) out, `_rows.rs`, `_fuzz.rs` and
# `test_support*` files out.
#
# EXEMPT, not read: the tier itself (`crates/geom-core/src/sym.rs` and
# `crates/geom-core/src/sym/`), where the atom is consumed, and every
# file that DEFINES `fn copysign(` (the scalar impls, which forward it,
# and `real.rs`, the trait's home).
#
# BLIND SPOTS: a provided method in an exempt file that calls
# `.copysign(` or `.unit_sign(` (as `Real::unit_sign` itself does) is
# read only where it is called; a call spelled as a path
# (`Real::unit_sign(x)`, `T::copysign(x, s)`) or passed by name
# (`.map(T::unit_sign)`) is not matched; a `#[cfg(test)]` item that is
# not a module is read.
#
# THE CLASSES. Each marker names one:
#   asked   the nominal census was re-asked with the site in the tree;
#           WHY says what sign it transfers and why its `X` is clear of
#           zero, or why a zero's sign bit serves either branch
#   owed    the site arrived without the census re-asked; WHY names the
#           `work/` row that owes it
#
# The marker is read by `site_markers.py`: on the site's line or above
# it in the same statement, the nearest one wins. The gate reds on an
# unmarked site, an unknown class, a marker with no reason and a stale
# marker.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
CLASSES_RE='^(asked|owed)$'

gate() {
  gate_require_crate_sources
  local sites=$GATE_VIEW_FILE.mint-sites lines=$GATE_VIEW_FILE.mint-lines files=$GATE_VIEW_FILE.mint-files
  local total
  if ! total=$(python3 - "$sites" "$lines" "$files" <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

sites_path, lines_path, files_path = sys.argv[1:4]
CALL = re.compile(r"\.(copysign|unit_sign)\s*\(")
TEST_NAME = re.compile(r"(?:_rows|_fuzz)\.rs$|^test_support")


def exempt(path, text):
    return (path == "crates/geom-core/src/sym.rs"
            or path.startswith("crates/geom-core/src/sym/")
            or re.search(r"\bfn\s+copysign\s*\(", text) is not None)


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


files = sorted(glob.glob("crates/*/src/**/*.rs", recursive=True))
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
                or any(path.startswith(d) for d in test_dirs) or exempt(path, code[path])):
            continue
        read.append(path)
        text = without_test_mods(code[path])
        rows = text.split("\n")
        for n, row in enumerate(rows, 1):
            if row.strip():
                view.write(f"{path}:{n}:{row}\n")
        for m in CALL.finditer(text):
            # A site as `site_markers.py` reads it: the file, its line, the
            # method's name, its ordinal among that name's calls on the
            # line, and the line's text.
            word = m.group(1)
            n = text.count("\n", 0, m.start()) + 1
            row_start = text.rfind("\n", 0, m.start()) + 1
            ordinal = len(re.findall(r"(?<![A-Za-z0-9_])" + word + r"(?![A-Za-z0-9_])", text[row_start:m.end()]))
            sites.write(f"{path}\t{n}\t{word}\t{ordinal}\t{rows[n - 1].replace(chr(9), ' ')}\n")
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
  marked=$(python3 -I "$MARKERS" copysign-mint "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v OK="$CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // copysign-mint: CLASS — WHY)"; next }
    # path, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($3 == "-") print "UNMARKED " $2
      else if ($3 !~ OK) print "CLASS " $2 ": `" $3 "` is not a class (the header lists them)"
      else if ($4 ~ /^[ \t]*$/) print "CLASS " $2 ": " $3 " with no reason"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a copysign atom is minted outside the symbolic tier with no marker (above) — re-ask m10_10_evidence_interval's sym12_the_copysign_census_at_the_nominal on the measured documents and mark the site '// copysign-mint: asked — WHY', or mark it '// copysign-mint: owed — <the work/ row that owes the re-ask>'"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a copysign-mint marker has a class the header does not list, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a copysign-mint marker covers no mint site (above; the walk up from every site stops before it, or its site is gone): remove it with the call it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every copysign mint site outside the symbolic tier is marked with its class ($total in all)"
}

plant_new_site() {
  printf 'pub fn s(a: f64, b: f64) -> f64 {\n    a.copysign(b)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_unit_sign() {
  printf 'pub fn s(a: f64) -> f64 {\n    a.unit_sign()\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_marked() {
  printf 'pub fn s(a: f64, b: f64) -> f64 {\n    // copysign-mint: asked — b is decided clear of zero above\n    a.copysign(b)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_second_unmarked() {
  printf 'pub fn s(a: f64, b: f64) -> f64 {\n    // copysign-mint: asked — the first\n    let c = a.copysign(b);\n    c.unit_sign()\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_stale() {
  printf 'pub fn s(a: f64) -> f64 {\n    // copysign-mint: owed — a site that went\n    a.abs()\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_bad_class() {
  printf 'pub fn s(a: f64, b: f64) -> f64 {\n    // copysign-mint: measured — no such class\n    a.copysign(b)\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A comment, a string, a test module, the tier, and a file that defines
# `fn copysign(` are not sites.
plant_not_sites() {
  printf '// a.copysign(b)\npub const S: &str = "a.unit_sign()";\n#[cfg(test)]\nmod tests {\n    fn f(a: f64, b: f64) -> f64 { a.copysign(b) }\n}\n' >> "$1/crates/clean/src/lib.rs"
  mkdir -p "$1/crates/geom-core/src/sym" "$1/crates/scalar/src"
  printf 'fn f(a: f64, b: f64) -> f64 { a.copysign(b) }\n' > "$1/crates/geom-core/src/sym/rule.rs"
  printf 'fn f(a: f64, b: f64) -> f64 { a.copysign(b) }\n' > "$1/crates/geom-core/src/sym.rs"
  printf 'impl R for S {\n    fn copysign(self, s: Self) -> Self { self.0.copysign(s.0) }\n}\n' > "$1/crates/scalar/src/lib.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "with no marker" plant_new_site
  gate_selftest_case "with no marker" plant_unit_sign
  gate_selftest_case "with no marker" plant_second_unmarked
  gate_selftest_case "covers no mint site" plant_stale
  gate_selftest_case "is not a class" plant_bad_class
  gate_selftest_passes "a marked site" plant_marked
  gate_selftest_passes "a comment, a string, a test module, the tier and a forwarding impl" plant_not_sites
  printf '%s selftest OK: passes a clean fixture, a marked site, and calls in comments, strings, test modules, the tier and a file defining fn copysign; fires on an unmarked .copysign( and .unit_sign(, a second call under another statement'"'"'s marker, a stale marker and an unknown class\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
