#!/usr/bin/env bash
# from-f64-allowlist.sh — `Real::from_f64` is called by the doors a
# constant enters by, by a scalar's own impl, with a literal, at the
# concrete `Interval`, or at a site a work item still owes, each site
# carrying its class and reason where it is written. ONE
# home; ci.yml's `lint` job runs every gate in this directory.
#
# THE SUBJECT (`crates/geom-core/README.md`, DL5.2, the table's last
# row). `Real::from_f64` embeds an `f64` exactly, and at the symbolic
# scalar (`geom_core::Sym`) that embedding is a `Lit`: the claim that
# the number is the same at every valuation of the document's unknowns.
# A constant of the model is, and it enters through the door that shows
# why it is one. The gate's `door` class is the row's doors:
#
#   a number the source wrote   `Real::lit(geom_core::lit!(..))`
#   an integer                  `Real::integer(n)`
#   a share (a knot, a break)   `Real::share(geom_core::Share)`
#   a setting of the run        `geom_core::BandWidth::at`,
#                               `geom_core::RoundingReach::at`
#   an authored value           the document's parameter door
#                               (`editor_core::expr::authored`), and the
#                               programmatic author's (`pncad::real`)
#   a test's number             `geom_core::test_support::fixture`
#
# The first four take no `f64`. No door enters a quotient as a bare
# number: a station is `Real::station`, formed at the scalar from its
# span's ends, and calls no `from_f64` of its own. The two authored
# doors take an `f64` and check nothing, and their callers are not
# marked: a call that names an authored door states that its number is
# authored, and that name is the decision (Ev, PR 8965). The test's door takes an `f64` too, and
# what holds it is that only test builds compile it: its module is
# declared under `cfg(any(test, feature = "test-support"))`, which this
# gate reads (TESTDOOR), and no manifest wires that feature onto a
# non-dev edge (`test-features-dev-only.sh`). Its callers are test
# code and are not listed.
#
# OUTSIDE THE RULE: a point of the concrete `Interval`. The table
# governs generic `T`; code at a concrete scalar answers for that
# scalar's contract alone, and at the concrete `Interval` an embed
# claims only that the `f64` is exact (the paragraph after the table).
# A site whose receiver is spelled `Interval` (`Interval::from_f64`,
# `<Interval as Real>::from_f64`, with or without the `geom_core::`
# path) is classed `concrete`, and its reason says why the `f64` is
# exact: an `f64` that is not has no business there either, and the
# marker is where a new one is read.
#
# Anything else that reaches `from_f64` is one of the things DL5.2
# sorts elsewhere (a bound, a place, data built at `f64`, a solved
# value) or a constant not yet on its door, and is marked against the
# work item that owns it until it lands. What CATCHES a laundered
# value is the re-valuation row,
# `crates/editor-core/tests/revalue_corpus.rs`.
#
# THE SCAN is the production code (`lib.sh`'s reader, `#[cfg(test)]`
# dropped) of every crate under `crates/*/src` and every demo under
# `demos/*/src`, read in the statement view so a call rustfmt wraps
# over lines is one record. Every `from_f64` as a word is a site (a
# call `T::from_f64(x)`, a qualified `<Interval as Real>::from_f64(x)`
# and a point-free `.map(T::from_f64)` alike) except a definition
# (`fn from_f64`).
#
# EXEMPT BY SHAPE, and nothing else: an argument built only from
# numeric literals (`0.5`, `-1e-3`, `2_f64`), SCREAMING_CASE constant
# paths (`f64::consts::PI`, `geom_core::UNIT_ROUNDOFF`), `as f64`,
# grouping parentheses and binary `+ - * /`. Each is a constant at
# compile time; each is a site `Real::lit` will take, and the gate
# prints how many are left. A dereference (`*LAZY`) and a call
# (`SCREAMING_FN()`) are not constant shapes and are marked. An argument
# the statement view cut at a `{` (a block, an `if`) is never exempt.
#
# THE MARKER. Every other site carries its reviewed class where it is
# written, as an ordinary comment line
#
#   // from_f64: CLASS — REASON
#
# on the site's line or above it in the same statement. The walk up
# from a site passes comment-only lines and the lines of its own
# statement and stops where another statement ends (a line ending in
# `;`, `{` or `}`, a match arm's `,`, a blank line, a `fn`, an
# attribute), so a marker covers the statement it heads and never a
# later one; the nearest marker the walk meets is the site's, so one
# marker covers every site of its statement below it, and two sites of
# one statement with different classes each carry their own. The walk
# is `site_markers.py`'s. There is no table: a new site carries its
# marker, and a site that goes takes its marker with it.
#
# THE CLASSES (the marker's CLASS). Three are no debt. What the gate
# holds of each, and what stays a reviewer's label:
#
#   door          a door's one step to the scalar. HELD: the file, the
#                 function's name and the argument's text are one of
#                 FROM_F64_DOORS, and the entry counts one site; a door
#                 that takes an `f64` (the document's) is crate-private,
#                 the public exceptions being the programmatic author's
#                 and the test's (FROM_F64_PUBLIC_DOORS), the second
#                 held to a module only test builds compile (TESTDOOR);
#   scalar        a `Real` impl's own embed, forwarding to its value
#                 scalar's. HELD: the site stands in a method written
#                 `fn from_f64(x: f64) -> Self` (or `from_computed`, or
#                 `-> Self::Value` where the embed leaves the tangent
#                 off), which no free function can be, and the last
#                 `impl` or `trait` the file opened before it is
#                 `impl .. Real for ..`;
#   concrete      a point of the concrete `Interval`. HELD: it stands
#                 only at a receiver spelled `Interval`, and every such
#                 site carries it. A LABEL: that the `f64` is exact;
#   owed(R)       a site the work item R owns: a place, a bound, data
#                 built at `f64`, an edge's parameter end, or a constant
#                 of one of the four sources that is not yet on its
#                 door. Each marker goes when its site does.
#
# R owns its sites while its file has a `status:` line that is not
# `closed`: `open`, `dispatched`, and `parked` or `deferred` too (the
# debt is scheduled, not gone). An item with no status line owns nothing.
#
# WHAT REDS, each with its own tag:
#
#   UNMARKED  a site no marker covers;
#   STALE     a marker no site's walk meets (its site moved onto a
#             door: the marker goes in the same change);
#   CLASS     a marker whose class is not one of the above, whose reason
#             is empty, that does not parse as `CLASS — REASON`, or
#             whose owed class names a work item that does not own it
#             (missing, no status line, or closed);
#   WHERE     a class that is no debt, marked where the gate holds it
#             may not stand (a door the second site of its key), a point
#             of the concrete `Interval` classed anything but
#             `concrete`, or a door taking an `f64` whose function is
#             public;
#   UNITSPAN  a `station(T::zero(), T::one(), …)` in production: the
#             unit span's station is the bare quotient. Read on the
#             statement view, by that spelling of the two ends at any
#             generic letter; a unit span held in two bindings first is
#             not seen;
#   TESTDOOR  the test door's module is not declared under
#             `cfg(any(test, feature = "test-support"))`, so a
#             production build would compile a door that takes an `f64`.
#
# KNOWN GAPS. What a token scan cannot see; the re-valuation row sees
# each wherever the corpus reaches it.
#   - The bare door is still a trait method: nothing in the type stops a
#     new caller, only its marker. It closes when the literal sites have
#     moved onto `Real::lit` and the owed list is empty.
#   - A door that takes an `f64`: `editor_core::expr::authored` and
#     `pncad::real` admit whatever a caller hands them, and no caller
#     is read.
#   - The other doors, each admitting a computed number the type cannot
#     see: an integer cast from a computed float into `Real::integer`,
#     `Share::of` or `Real::station` (`(x * 1e9) as i64`), which is
#     silent here;
#     a `Band` built or padded from a computed `f64` (`Band::new`,
#     `Band::padded`) into a `BandWidth`; a hand-written `impl Constant`
#     whose value reads the build environment (`env!`).
#   - `scalar` reads the last `impl` the file opened and not where it
#     closed (the view holds no braces): an inherent method of that
#     exact signature in an `impl` with no generics that the reader
#     takes for the same block is not told apart.
#   - A helper that passes an `f64` through to a listed site
#     (`Knots::lift(T::from_f64)`, `scale_pow2(k)`, `apart_along(.., pad,
#     ..)`): a new caller handing it a computed value adds no site.
#   - A name: a point-free use bound to a local (`let f = T::from_f64;`)
#     is one `<fn>` site and the calls through `f` are not read.
#   - A marker covers its statement: a new site written into a statement
#     that already carries one, below it, is covered by it unread.
#   - A SCREAMING_CASE local
#     (`#[allow(non_snake_case)] let N = x.lo();`) reads as a constant
#     path.
#   - The receiver is text: a type alias of `Interval` is not read as
#     concrete, which cries wolf; a local type NAMED `Interval` would be,
#     which does not; and `Self::from_f64` inside an inherent `impl
#     Interval` is not read as concrete and is marked as a generic site.
#   - A concrete `Interval` point is no claim at `Sym` or at a dual, and
#     the gate does not ask what the number was: a bound entered as a
#     point and then handed to generic code as `T = Interval` is not
#     seen.
#   - The test door's callers: the gate holds that only test builds
#     compile the door and reads none of its calls. A feature a build
#     COMMAND turns on (`--all-features`) compiles it into that build.
#   - A `Lit` picked at run time from a table or a `const`-generic
#     marker (a selection among constants the source wrote); a count
#     past 2^53 in a wide integer (the nearest `f64`).
#   - `Real::from_computed` (`from-computed-sites.sh`'s subject), test
#     code, a `paste!`-built name and a macro body as expanded, and
#     every root outside `crates/*/src` and `demos/*/src`: `tools/`,
#     `benches/`, `examples/`, `build.rs`, and top-level crates such as
#     `interval-transcendentals/`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
FROM_F64_MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

FROM_F64_RULES=(UNMARKED STALE CLASS WHERE TESTDOOR UNITSPAN)

from_f64_rule_message() {
  case "$1" in
    UNMARKED) printf '%s' "a from_f64 site that is neither a literal nor marked. A number the source wrote enters through Real::lit(geom_core::lit!(..)), an integer through Real::integer, a share that f64 structure holds (a knot, a break) through Real::share(Share::of(i, n)), a band through BandWidth::at, the rounding reach through RoundingReach::at, an authored value through the document's parameter door, a test's number through geom_core::test_support::fixture; i of n along a span is Real::station(t0, t1, i, n), formed at T; a place goes to a place-taking evaluator as an f64, a bound decides at f64, data is built at T. A point of the concrete Interval is marked '// from_f64: concrete — <why the f64 is exact>'; a site that cannot move yet is marked '// from_f64: owed(<work item>) — <reason>', on its line or above it in the same statement" ;;
    STALE) printf '%s' "a '// from_f64:' marker covers no site (the walk up from every site stops before it, or its site is gone): remove it in the change that removed its site, or move it into the statement it is about" ;;
    CLASS) printf '%s' "a '// from_f64:' marker has an unknown class, an empty reason, does not parse as 'CLASS — REASON', or is owed to no work item under work/ that owns it (a status line, not closed)" ;;
    WHERE) printf '%s' "a '// from_f64:' marker's class may not stand at its site: a door only as the one site FROM_F64_DOORS names by file, function and argument (crate-private if it takes an f64, but for FROM_F64_PUBLIC_DOORS), a scalar impl only in a fn from_f64 or fn from_computed under an impl of Real, concrete exactly at a receiver spelled Interval; anything else is owed(<work item>)" ;;
    UNITSPAN) printf '%s' "a station of the unit span, station(T::zero(), T::one(), i, n), is a quotient entered as a bare number under another name: form the station on the span it is then carried onto (Real::station with that span's ends, or the span type's own method), or, where the parameter itself is what the code names, write T::integer(i) / T::integer(n)" ;;
    TESTDOOR) printf '%s' "the test door (geom_core::test_support::fixture) takes an f64 and checks nothing, so only test builds may compile it: declare its module under $FROM_F64_TEST_DOOR_CFG" ;;
  esac
}

# The sites, one per line over the statement view on stdin:
# `file<TAB>line<TAB>word<TAB>ordinal<TAB>argument<TAB>fn<TAB>visibility
# <TAB>receiver<TAB>impl<TAB>text`, the first four and the last saying
# where it stands for `site_markers.py` (the line its record starts at,
# the word matched and which match of it in the record). The receiver
# is `Interval` where the call names that type, `-` anywhere else.
from_f64_sites() {
  gate_record_awk '
    {
      if (!gate_record_split($0)) next
      t = GR_TEXT
      # The `fn` a site stands in: the last one the file declared before
      # it, and whether that declaration is bare `pub` (public API) or
      # crate-private (`pub(crate)`, `pub(super)` or none).
      if (GR_FILE != file) { file = GR_FILE; fn = "-"; vis = "-"; imp = "-"; under = 0 }
      # The embed of a `Real` impl: the last `impl` or `trait` the file
      # opened is an impl of `Real`, and the `fn` is the trait method as an
      # impl writes it (`fn from_f64(x: f64) -> Self`, or `-> Self::Value`
      # where the embed leaves the tangent off, which no free function can
      # be). The view holds no braces, so where an impl ends is not read.
      if (t ~ /(^|[^A-Za-z0-9_])impl([ \t]|<)/) under = (t ~ /Real[ \t]+for[ \t]/)
      if (t ~ /^[ \t]*(pub([ \t]*[(][^)]*[)])?[ \t]+)?(unsafe[ \t]+)?trait[ \t]/) under = 0
      if (t ~ /(^|[^A-Za-z0-9_])fn[ \t]/) imp = (under && t ~ /^[ \t]*fn[ \t]+(from_f64|from_computed)[ \t]*[(][a-z_]+:[ \t]*f64[)][ \t]*->[ \t]*Self(::Value)?[ \t]*$/) ? "real-impl" : "-"
      if (match(t, /(^|[^A-Za-z0-9_])fn[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        decl = substr(t, RSTART, RLENGTH); head = substr(t, 1, RSTART)
        sub(/^.*fn[ \t]+/, "", decl); fn = decl
        vis = (head ~ /(^|[^A-Za-z0-9_])pub[ \t]*$/) ? "pub" : "private"
      }
      at = GR_FILE "\t" GR_LINE
      o = 0
      while (match(t, /(^|[^A-Za-z0-9_])from_f64([^A-Za-z0-9_]|$)/)) {
        o++
        pre = substr(t, 1, RSTART)
        s = RSTART + (substr(t, RSTART, 1) ~ /[A-Za-z0-9_]/ ? 0 : 1) + 8
        rest = substr(t, s)
        t = rest
        if (pre ~ /fn[ \t]+$/) continue
        recv = "-"
        if (pre ~ /(^|[^A-Za-z0-9_:])(geom_core::)?Interval::$/) recv = "Interval"
        if (pre ~ /<[ \t]*(geom_core::)?Interval[ \t]+as[ \t]+(geom_core::)?Real[ \t]*>::$/) recv = "Interval"
        sub(/^[ \t]+/, "", rest)
        if (substr(rest, 1, 1) != "(") { print at "\tfrom_f64\t" o "\t<fn>\t" fn "\t" vis "\t" recv "\t" imp "\t" GR_TEXT; continue }
        d = 0; a = ""
        for (i = 1; i <= length(rest); i++) {
          c = substr(rest, i, 1)
          if (c == "(") { d++; if (d == 1) continue }
          else if (c == ")") { d--; if (d == 0) break }
          a = a c
        }
        # rustfmt leaves a trailing comma on a call it wraps.
        gsub(/[ \t]+/, " ", a); sub(/^ /, "", a); sub(/ ?,? ?$/, "", a)
        # The record ended inside the call: the view cut it at a `{`.
        if (d != 0 || a == "") a = "<block> " a
        print at "\tfrom_f64\t" o "\t" a "\t" fn "\t" vis "\t" recv "\t" imp "\t" GR_TEXT
      }
    }'
}

# One token of an exempt argument, once `as f64`, the operators and the
# parentheses are spaces: a numeric literal or a constant path.
# Bracket classes, never `\.` or `\(`: the patterns reach `awk` through
# `-v`, which processes backslash escapes, and gawk and mawk do not agree
# on what is left (`certification-doors.sh`, CERT_GLOB_RE).
FROM_F64_TOKEN_RE='^([0-9][0-9_]*([.][0-9_]*)?([eE][0-9]+)?(_?f64)?|([A-Za-z_][A-Za-z0-9_]*::)*[A-Z][A-Z0-9_]*)$'
FROM_F64_CLASS_RE='^(door|scalar|concrete|owed[(][A-Za-z0-9_.-]+[)])$'
# Where a class that is no debt may stand.
# A door is its file, its function and its argument, `:`-joined, the
# argument's parentheses and spaces written `_`.
FROM_F64_DOORS=(
  crates/geom-core/src/constant.rs:lit:c.0
  crates/geom-core/src/constant.rs:integer:n.to_f64__
  crates/geom-core/src/constant.rs:share:s.get__
  crates/geom-core/src/test_support.rs:fixture:x
  crates/geom-core/src/predicate.rs:at:self.0
  crates/geom-core/src/tolerance.rs:at:self.0
  crates/editor-core/src/expr.rs:authored:value
  crates/pncad/src/authoring.rs:real:x
)
FROM_F64_PUBLIC_DOORS=(
  crates/geom-core/src/predicate.rs:at
  crates/geom-core/src/tolerance.rs:at
  crates/pncad/src/authoring.rs:real
  crates/geom-core/src/test_support.rs:fixture
)
# The test's door: its file, and the declaration of its module, which
# the line before must gate to test builds.
FROM_F64_TEST_DOOR=crates/geom-core/src/test_support.rs
FROM_F64_TEST_DOOR_MOD=crates/geom-core/src/lib.rs
FROM_F64_TEST_DOOR_CFG='#[cfg(any(test, feature = "test-support"))]'

gate() {
  gate_require_crate_sources
  gate_production_sources
  local files=("${GATE_PRODUCTION_FILES[@]}") f
  if [ -d demos ]; then
    while IFS= read -r f; do files+=("$f"); done < <(find demos/*/src -type f -name '*.rs' 2>/dev/null | sort)
  fi
  # The views go through files, and hold only the files that spell a word
  # the walks below read.
  local -a spelled=()
  mapfile -t spelled < <(gate_files_spelling 'from_f64|station' "${files[@]}")
  local view=$GATE_VIEW_FILE.view lines=$GATE_VIEW_FILE.lines
  if ! (gate_rust_code --skip-cfg-test --statements ${spelled[@]+"${spelled[@]}"}) > "$view" ||
    ! (gate_rust_code --skip-cfg-test ${spelled[@]+"${spelled[@]}"}) > "$lines"; then
    gate_error "$(gate_name): the shared Rust reader could not build the statement view, so what it did not match is unknown — that is not a pass"
    exit 1
  fi
  local sites status=0
  sites=$(from_f64_sites < "$view") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the site walk over the statement view" "$status" \
    "What it did not read is unknown."
  # A literal needs no marker; every other site goes to the marker walk.
  local shaped
  status=0
  shaped=$(printf '%s\n' "$sites" | awk -F'\t' -v TOKEN_RE="$FROM_F64_TOKEN_RE" '
    function constant_shape(a,    k, n, tok, b) {
      if (a ~ /^</) return 0
      # A call, and a dereference (a `*` with no operand before it), are
      # not constant shapes.
      if (a ~ /[A-Za-z0-9_][ \t]*[(]/) return 0
      b = a; gsub(/[ \t]/, "", b)
      if (b ~ /(^|[-+*\/(])[*]/) return 0
      gsub(/[ \t]as[ \t]+f64/, " ", a)
      gsub(/[eE][-+]/, "e", a)
      gsub(/[-+*\/()]/, " ", a)
      n = split(a, tok, /[ \t]+/)
      for (k = 1; k <= n; k++) if (tok[k] != "" && tok[k] !~ TOKEN_RE) return 0
      return 1
    }
    NF >= 10 { if (constant_shape($5)) print "LIT"; else print "SITE\t" $0 }') || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the literal walk" "$status" "What it did not sort is unknown."
  local marked
  status=0
  marked=$(python3 "$FROM_F64_MARKERS" from_f64 \
    <(printf '%s\n' "$shaped" | sed -n 's/^SITE\t//p') \
    "$lines" \
    <(printf '%s\n' "${files[@]}")) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  if [ "${FROM_F64_DUMP:-}" = 1 ]; then printf '%s\n' "$marked"; exit 0; fi
  local verdicts
  status=0
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' \
    -v LITS="$(printf '%s\n' "$shaped" | grep -c '^LIT$' || true)" \
    -v CLASS_RE="$FROM_F64_CLASS_RE" \
    -v DOORS="${FROM_F64_DOORS[*]}" \
    -v PUBLIC_DOORS="${FROM_F64_PUBLIC_DOORS[*]}" '
    BEGIN {
      n = split(DOORS, st, " "); for (i = 1; i <= n; i++) door[st[i]] = 1
      n = split(PUBLIC_DOORS, st, " "); for (i = 1; i <= n; i++) public_door[st[i]] = 1
    }
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // from_f64: CLASS — REASON)"; next }
    NF >= 9 {
      file = $1; arg = $2; fn = $3; vis = $4; recv = $5; imp = $6; cls = $8; why = $9
      site = $7 ": from_f64(" arg ") in " fn
      if (cls == "-") { print "UNMARKED " site; next }
      if (cls !~ CLASS_RE) { print "CLASS " site ": class " cls; next }
      if (why ~ /^[ \t]*$/) print "CLASS " site ": " cls " with no reason"
      # A class that is no debt says where it may stand, and the gate
      # holds it there.
      if (recv == "Interval") {
        if (cls != "concrete") print "WHERE " site " (a point of the concrete Interval is classed concrete)"
        concrete++
        next
      }
      if (cls == "concrete") { print "WHERE " site " (concrete stands only at a receiver spelled Interval)"; next }
      item = arg; gsub(/[() ]/, "_", item)
      if (cls == "door") {
        key = file ":" fn ":" item
        if (!(key in door)) print "WHERE " site " (not a door the gate names by file, function and argument: FROM_F64_DOORS)"
        else if (++doors[key] > 1) print "WHERE " site " (a door is one site, and " key " has another)"
        if (vis == "pub" && !((file ":" fn) in public_door)) print "WHERE " site ": " fn " is public: a door that takes an f64 is private to its crate"
      }
      if (cls == "scalar" && ((fn != "from_f64" && fn != "from_computed") || imp != "real-impl")) print "WHERE " site " (a scalar impl stands only in its own fn from_f64 or fn from_computed under an impl of Real)"
      listed_n++
      if (match(cls, /\(.*\)/)) {
        print "OWED " substr(cls, RSTART + 1, RLENGTH - 2) "\t" site
        owed_n++
      }
    }
    END { printf "COUNT %d %d %d %d\n", LITS + 0, listed_n + 0, owed_n + 0, concrete + 0 }') || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker check" "$status" "What it did not compare is unknown."
  # An owed class names a work item that still owns the site: an item
  # file under `work/` with a `status:` line that is not `closed`.
  local owed row entry item
  owed=$(printf '%s\n' "$verdicts" | sed -n 's/^OWED //p' | sort -u)
  while IFS=$'\t' read -r row entry; do
    [ -n "$row" ] || continue
    item=$(find work -name "$row.md" -type f 2>/dev/null | head -1)
    if [ -z "$item" ]; then
      verdicts=$(printf '%s\nCLASS %s (no work item %s)' "$verdicts" "$entry" "$row")
    elif ! grep -q '^status:' "$item"; then
      verdicts=$(printf '%s\nCLASS %s (work item %s has no status line)' "$verdicts" "$entry" "$row")
    elif grep -q '^status: closed' "$item"; then
      verdicts=$(printf '%s\nCLASS %s (work item %s is closed)' "$verdicts" "$entry" "$row")
    fi
  done <<< "$owed"
  # No station of the unit span: the spelling, at any generic letter.
  local unit
  unit=$(grep -E 'station[[:space:]]*\([[:space:]]*[A-Za-z_][A-Za-z0-9_:<>]*::zero\(\)[[:space:]]*,[[:space:]]*[A-Za-z_][A-Za-z0-9_:<>]*::one\(\)' < "$view" || true)
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    verdicts=$(printf '%s\nUNITSPAN %s' "$verdicts" "$line")
  done <<< "$unit"
  # The test door is compiled by test builds only: the line before its
  # module's declaration is the `cfg`.
  if [ -f "$FROM_F64_TEST_DOOR" ] && ! grep -B1 -E '^pub mod test_support;' "$FROM_F64_TEST_DOOR_MOD" 2>/dev/null | head -1 | grep -qxF "$FROM_F64_TEST_DOOR_CFG"; then
    verdicts=$(printf '%s\nTESTDOOR %s: `pub mod test_support;` is not declared under %s' "$verdicts" "$FROM_F64_TEST_DOOR_MOD" "$FROM_F64_TEST_DOOR_CFG")
  fi
  local rule line hit any=false
  for rule in "${FROM_F64_RULES[@]}"; do
    hit=false
    while IFS= read -r line; do
      case "$line" in
        "$rule "*) printf 'FROM-F64 %s: %s\n' "$rule" "${line#"$rule "}"; hit=true ;;
      esac
    done <<< "$verdicts"
    if [ "$hit" = true ]; then
      any=true
      gate_error "$(gate_name) $rule: $(from_f64_rule_message "$rule")"
    fi
  done
  [ "$any" = false ] || exit 1
  local lit listed owed_n concrete_n
  read -r lit listed owed_n concrete_n < <(printf '%s\n' "$verdicts" | sed -n 's/^COUNT //p')
  GATE_SCAN_FILES=${#files[@]}
  gate_ok "every from_f64 in crates/*/src and demos/*/src production code is a literal ($lit, each one Real::lit will take) or carries its marker: a point of the concrete Interval ($concrete_n), the doors, a scalar's impl, and $owed_n sites still owed to open work items ($listed in all); and the test door's module is compiled by test builds only"
}

# --- SELF-TEST ---------------------------------------------------------
#
# The clean fixture is a tree of its own: a door, the test door in a
# module test builds alone compile, a scalar impl, a concrete point,
# owed sites, literals, and the work items an owed class names.
fixture_file=crates/geom/src/lib.rs
door_file=crates/geom-core/src/constant.rs
authored_file=crates/editor-core/src/expr.rs
support_file=crates/geom-core/src/test_support.rs
support_mod=crates/geom-core/src/lib.rs

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom/src" "$1/crates/geom-core/src" "$1/crates/editor-core/src" "$1/work/geom"
  printf 'pub(crate) fn integer<T: Real, N: Integer>(n: N) -> T {\n    // from_f64: door — the integer door\n    T::from_f64(n.to_f64())\n}\n' > "$1/$door_file"
  printf 'pub(crate) fn authored<T: Real>(value: f64) -> T {\n    // from_f64: door — the parameter door\n    T::from_f64(value)\n}\nfn leaf<T: Real>(q: Q) -> T {\n    authored(q.value) + q.coord.authored() + Coord::authored(q)\n}\n' > "$1/$authored_file"
  printf 'pub fn fixture<T: Real>(x: f64) -> T {\n    T::from_f64(x) // from_f64: door — the test door\n}\n' > "$1/$support_file"
  printf 'pub mod real;\n%s\npub mod test_support;\n' "$FROM_F64_TEST_DOOR_CFG" > "$1/$support_mod"
  {
    printf 'pub fn f<T: Real>(foot: P) -> T {\n'
    printf '    let a = T::from_f64(0.5) + T::from_f64(f64::consts::PI) + T::from_f64(2.0 * K as f64);\n'
    printf '    // A note about the foot.\n    // from_f64: owed(owed-row) — a foot, owed\n'
    printf '    let b = T::from_f64(\n        foot.x,\n    );\n'
    printf '    // from_f64: owed(owed-row) — a point-free lift, owed\n'
    printf '    let _ = v.map(T::from_f64);\n'
    printf '    a + b\n}\n'
    printf 'impl Real for X {\n    fn from_f64(x: f64) -> Self {\n        // from_f64: scalar — the impl forwards\n        X(Y::from_f64(x))\n    }\n    fn from_computed(x: f64) -> Self::Value {\n        // from_f64: scalar — the impl forwards\n        Y::from_f64(x)\n    }\n}\n'
    printf 'fn hull(lo: f64) -> Interval {\n    // from_f64: concrete — an end the hull is formed at, exact\n    Interval::from_f64(lo) + <Interval as Real>::from_f64(lo) + <geom_core::Interval as geom_core::Real>::from_f64(lo)\n}\n'
    printf 'fn mix<T: Real>(lo: f64, foot: P) -> (T, Interval) {\n    (\n        // from_f64: owed(owed-row) — a foot, owed\n        T::from_f64(foot.z),\n        // from_f64: concrete — an end, exact\n        Interval::from_f64(lo),\n    )\n}\n'
    printf '#[cfg(test)]\nmod tests {\n    fn t() { let _ = T::from_f64(x.lo()); }\n}\n'
  } > "$1/$fixture_file"
  printf -- '---\nid: owed-row\nstatus: open\n---\n' > "$1/work/geom/owed-row.md"
}

plant_unlisted() { printf 'pub fn g<T: Real>(r: R) -> T {\n    T::from_f64(r.lo())\n}\n' >> "$1/$fixture_file"; }
plant_unlisted_wrapped() {
  printf 'pub fn g<T: Real>(r: R) -> T {\n    T::from_f64(\n        r.hi(),\n    )\n}\n' >> "$1/$fixture_file"
}
plant_unlisted_point_free() { printf 'pub fn g() {\n    let _ = w.map_scalar(T::from_f64);\n}\n' >> "$1/$fixture_file"; }
plant_unlisted_qualified() { printf 'pub fn g<T: Real>(r: R) -> T {\n    <T as Real>::from_f64(r.root)\n}\n' >> "$1/$fixture_file"; }
plant_one_more_in_marked_fn() { sed -i 's/^pub fn f<T: Real>(foot: P) -> T {$/&\n    let _ = T::from_f64(foot.x);/' "$1/$fixture_file"; }
plant_unlisted_other_crate() {
  mkdir -p "$1/crates/topo/src"
  printf 'pub fn g<T: Real>(u1: f64, u0: f64) -> T {\n    T::from_f64(u1 - u0)\n}\n' > "$1/crates/topo/src/lib.rs"
}
plant_unlisted_unwalked_crate() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn g<T: Real>(x: R) -> T {\n    T::from_f64(x.lo())\n}\n' > "$1/crates/planted/src/lib.rs"
}
plant_unlisted_demo() {
  mkdir -p "$1/demos/tour/src"
  printf 'pub fn g<S: Real>(r: f64) -> S {\n    S::from_f64(r)\n}\n' > "$1/demos/tour/src/main.rs"
}
plant_unlisted_block() { printf 'pub fn g<T: Real>(r: R) -> T {\n    T::from_f64({ r.lo() })\n}\n' >> "$1/$fixture_file"; }
plant_unlisted_block_constant_prefix() {
  printf 'pub fn g<T: Real>(r: R) -> T {\n    T::from_f64(SCALE * {\n        let m = r.lo();\n        m\n    })\n}\n' >> "$1/$fixture_file"
}
# A marker heads the statement before the site, not the site's own.
plant_marker_past_statement() {
  printf 'pub fn g<T: Real>(r: R) -> T {\n    // from_f64: owed(owed-row) — the low end\n    let m = r.lo();\n    T::from_f64(m)\n}\n' >> "$1/$fixture_file"
}
# A marker trailing the statement before the site is that statement's.
plant_marker_trailing_previous() {
  printf 'pub fn g<T: Real>(r: R) -> T {\n    let m = r.lo(); // from_f64: owed(owed-row) — the low end\n    T::from_f64(m)\n}\n' >> "$1/$fixture_file"
}
plant_relabel() {
  printf 'pub fn h<T: Real>(r: R) -> T {\n    // from_f64: %s — says it is fine\n    T::from_f64(r.root)\n}\n' "$2" >> "$1/$fixture_file"
}
plant_relabel_door() { plant_relabel "$1" door; }
plant_unlisted_deref() { printf 'pub fn g<T: Real>() -> T {\n    T::from_f64(*LAZY)\n}\n' >> "$1/$fixture_file"; }
plant_unlisted_call() { printf 'pub fn g<T: Real>() -> T {\n    T::from_f64(-SCREAMING_FN() * 2.0)\n}\n' >> "$1/$fixture_file"; }
plant_free_scalar() {
  printf 'pub fn from_computed<T: Real>(x: f64) -> T {\n    // from_f64: scalar — says it is an impl\n    T::from_f64(x)\n}\n' >> "$1/$fixture_file"
}
plant_trait_default_scalar() {
  printf 'pub trait Q: Real {\n    fn from_computed(x: f64) -> Self::Value {\n        // from_f64: scalar — says it is an impl\n        Self::Value::from_f64(x)\n    }\n}\n' >> "$1/$fixture_file"
}
plant_second_door() {
  printf 'impl Other {\n    pub fn integer<T: Real>(x: f64) -> T {\n        // from_f64: door — says it is the door\n        T::from_f64(x)\n    }\n}\n' >> "$1/$door_file"
}
plant_door_twice() {
  printf 'pub(crate) fn integer<T: Real, N: Integer>(n: N) -> T {\n    // from_f64: door — says it is the door too\n    T::from_f64(n.to_f64())\n}\n' >> "$1/$door_file"
}
plant_new_authored_caller() {
  printf 'pub fn g<T: Real>(x: f64) -> T {\n    crate::expr::authored::<T>(x.sqrt())\n}\n' > "$1/crates/editor-core/src/ratio.rs"
}
plant_one_more_authored_caller() { printf 'fn twig<T: Real>(x: f64) -> T {\n    let f = authored::<T>;\n    f(x)\n}\n' >> "$1/$authored_file"; }
plant_new_real_caller() {
  mkdir -p "$1/demos/tour/src"
  printf 'use pncad::prelude::*;\npub fn g<S: Real>(r: f64) -> S {\n    real(r.sqrt())\n}\n' > "$1/demos/tour/src/main.rs"
}
plant_qualified_real_caller() { printf 'pub fn g<T: Real>(r: f64) -> T {\n    pncad::authoring::real(r)\n}\n' >> "$1/$fixture_file"; }
plant_authored_callers() { plant_new_authored_caller "$1"; plant_one_more_authored_caller "$1"; }
plant_real_callers() { plant_new_real_caller "$1"; plant_qualified_real_caller "$1"; }
plant_retired_caller() { plant_relabel "$1" caller; }
plant_real_namesake() { printf 'pub fn g(r: f64) -> P {\n    let real = |x: f64| P(x);\n    real(r) + other.real(r)\n}\n' >> "$1/$fixture_file"; }
plant_relabel_scalar() { plant_relabel "$1" scalar; }
plant_relabel_concrete() { plant_relabel "$1" concrete; }
plant_relabel_fixture() { plant_relabel "$1" fixture; }
plant_concrete_owed() { sed -i 's/from_f64: concrete — an end the hull/from_f64: owed(owed-row) — an end the hull/' "$1/$fixture_file"; }
plant_one_more_concrete() { printf 'fn wide(i: usize, n: usize) -> Interval {\n    Interval::from_f64(i as f64 / n as f64)\n}\n' >> "$1/$fixture_file"; }
plant_concrete_in_a_new_file() {
  mkdir -p "$1/crates/topo/src"
  printf 'fn wide(x: f64) -> Interval {\n    Interval::from_f64(x)\n}\n' > "$1/crates/topo/src/lib.rs"
}
plant_unit_span_station() { printf 'pub fn g<T: Real>(i: u32, n: u32) -> T {\n    T::station(T::zero(), T::one(), i, n)\n}\n' >> "$1/$fixture_file"; }
plant_unit_span_station_wrapped() {
  printf 'pub fn g<S: Real>(i: u32, n: u32) -> S {\n    S::station(\n        S::zero(),\n        S::one(),\n        i,\n        n,\n    )\n}\n' >> "$1/$fixture_file"
}
# The unit span in a file with no `from_f64`.
plant_unit_span_alone() {
  mkdir -p "$1/crates/topo/src"
  printf 'pub fn g<T: Real>(i: u32, n: u32) -> T {\n    T::station(T::zero(), T::one(), i, n)\n}\n' > "$1/crates/topo/src/lib.rs"
}
plant_generic_beside_concrete() { sed -i 's/^fn hull(lo: f64) -> Interval {$/&\n    let _ = T::from_f64(lo);/' "$1/$fixture_file"; }
plant_test_door_in_every_build() { sed -i '/^#\[cfg(any(test, feature = "test-support"))\]$/d' "$1/$support_mod"; }
plant_test_door_under_another_cfg() { sed -i 's/^#\[cfg(any(test, feature = "test-support"))\]$/#[cfg(not(test))]/' "$1/$support_mod"; }
plant_second_test_door() {
  printf 'pub fn fixture<T: Real>(x: f64) -> T {\n    // from_f64: door — says it is the test door\n    T::from_f64(x)\n}\n' >> "$1/$fixture_file"
}
plant_public_door() { sed -i 's/^pub(crate) fn authored/pub fn authored/' "$1/$authored_file"; }
plant_stale() { sed -i 's/T::from_f64($/foot_t(/' "$1/$fixture_file"; }
plant_stale_on_a_literal() { printf 'pub fn g<T: Real>() -> T {\n    // from_f64: owed(owed-row) — a literal needs none\n    T::from_f64(0.5)\n}\n' >> "$1/$fixture_file"; }
plant_bad_class() { plant_relabel "$1" constant; }
plant_empty_reason() { sed -i 's/ — the integer door$/ —/' "$1/$door_file"; }
plant_no_dash() { sed -i 's/ — a point-free lift, owed$/ a point-free lift, owed/' "$1/$fixture_file"; }
plant_missing_row() { sed -i 's/owed(owed-row)/owed(no-such-row)/' "$1/$fixture_file"; }
plant_closed_row() { printf -- '---\nid: owed-row\nstatus: closed\n---\n' > "$1/work/geom/owed-row.md"; }
plant_statusless_row() { printf -- '---\nid: owed-row\n---\n' > "$1/work/geom/owed-row.md"; }
plant_parked_row() { printf -- '---\nid: owed-row\nstatus: parked\n---\n' > "$1/work/geom/owed-row.md"; }
plant_near_misses() {
  {
    printf '// T::from_f64(x.lo()) in a comment\n'
    printf '/// from_f64: a doc comment is not a marker\n'
    printf '/// a `// from_f64: caller` marker quoted in prose is not one\n'
    printf 'pub const WHY: &str = "T::from_f64(x.lo())";\n'
    printf 'pub fn k<T: Real>() -> T { T::from_f64x(1.0) + T::from_f64_bits(2) }\n'
    printf 'impl Real for Z {\n    fn from_f64(x: f64) -> Self { Z(x) }\n}\n'
    printf 'pub fn m<T: Real>() -> T { T::from_f64(-2.5e-3) + T::from_f64(3_f64) + T::from_f64(-K::MAX_TURN) }\n'
  } >> "$1/$fixture_file"
}

from_f64_case() {
  local rule=$1; shift
  gate_selftest_case "$(gate_name) $rule: " "$@"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_without_tool awk "the scan's file set was not decided"
  from_f64_case UNMARKED plant_unlisted
  from_f64_case UNMARKED plant_unlisted_wrapped
  from_f64_case UNMARKED plant_unlisted_point_free
  from_f64_case UNMARKED plant_unlisted_qualified
  from_f64_case UNMARKED plant_one_more_in_marked_fn
  from_f64_case UNMARKED plant_unlisted_other_crate
  from_f64_case UNMARKED plant_unlisted_unwalked_crate
  from_f64_case UNMARKED plant_unlisted_demo
  from_f64_case UNMARKED plant_unlisted_block
  from_f64_case UNMARKED plant_unlisted_block_constant_prefix
  from_f64_case UNMARKED plant_unlisted_deref
  from_f64_case UNMARKED plant_unlisted_call
  from_f64_case UNMARKED plant_marker_past_statement
  from_f64_case UNMARKED plant_marker_trailing_previous
  from_f64_case UNMARKED plant_generic_beside_concrete
  from_f64_case UNMARKED plant_one_more_concrete
  from_f64_case UNMARKED plant_concrete_in_a_new_file
  from_f64_case WHERE plant_free_scalar
  from_f64_case WHERE plant_trait_default_scalar
  from_f64_case WHERE plant_second_door
  from_f64_case WHERE plant_door_twice
  from_f64_case WHERE plant_relabel_door
  from_f64_case WHERE plant_relabel_scalar
  from_f64_case WHERE plant_relabel_concrete
  from_f64_case WHERE plant_concrete_owed
  from_f64_case WHERE plant_second_test_door
  from_f64_case WHERE plant_public_door
  from_f64_case CLASS plant_relabel_fixture
  from_f64_case CLASS plant_retired_caller
  from_f64_case UNITSPAN plant_unit_span_station
  gate_selftest_case "FROM-F64 UNITSPAN: crates/topo/src/lib.rs:" plant_unit_span_alone
  from_f64_case UNITSPAN plant_unit_span_station_wrapped
  from_f64_case TESTDOOR plant_test_door_in_every_build
  from_f64_case TESTDOOR plant_test_door_under_another_cfg
  from_f64_case STALE plant_stale
  from_f64_case STALE plant_stale_on_a_literal
  from_f64_case CLASS plant_bad_class
  from_f64_case CLASS plant_empty_reason
  from_f64_case CLASS plant_no_dash
  from_f64_case CLASS plant_missing_row
  from_f64_case CLASS plant_closed_row
  from_f64_case CLASS plant_statusless_row
  gate_selftest_passes "a parked work item still owns its site" plant_parked_row
  gate_selftest_passes "a new caller of the parameter door, in another file and as an alias" plant_authored_callers
  gate_selftest_passes "a new caller of pncad's real, under a glob and qualified" plant_real_callers
  gate_selftest_passes "a closure named real, and a method of that name, in a file that imports no pncad door" plant_real_namesake
  gate_selftest_passes "a comment, a doc comment, a marker quoted in prose, a string literal, longer names, a definition, literals and a SCREAMING_CASE constant in a marked file" \
    plant_near_misses
  printf '%s selftest OK: passes a clean fixture (a door, the parameter door and an unmarked caller beside two namesakes, a scalar impl, three spellings of a concrete Interval point under one marker, the test door under its cfg with a trailing marker, a wrapped owed call under a prose comment and a point-free one, a generic and a concrete site of one statement each with its own marker, literals, a cfg(test) site) and a parked owner; fires UNMARKED on a computed call, one wrapped over lines, a point-free use, a qualified call, one more in a marked fn, a site in another crate, in a crate the old list did not walk and in a demo, a block argument whether its prefix is empty or reads as a constant, a dereference and a call that read as constants, a site whose marker heads the statement before and one whose marker trails it, a generic call beside concrete ones, and a concrete point unmarked in a marked file and in a new one; WHERE on a site marked door, scalar or concrete where that class may not stand, on a concrete point marked owed, on a free fn from_computed marked scalar, on a second fn with a door name marked door and a door key marked twice, on a second fn named as the test door, and on a public door that takes an f64; TESTDOOR on the module of the test door declared under no cfg or under another; STALE on a marker whose site went away and one over a literal; CLASS on the retired classes fixture and caller, an unknown class, an empty reason, a marker with no dash, an owed class naming no work item, a closed one and one with no status; passes new callers of both authored doors and every near miss; and stays RED when awk cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
