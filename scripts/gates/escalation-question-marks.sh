#!/usr/bin/env bash
# escalation-question-marks.sh — every production `?` on a band
# decision inside a loop body or a climb's rung carries, at its site, why
# it is not a search's kept reading.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE INVARIANT. A loop that reads candidates until one decides, and
# returns the first reading the band does not decide by `?`, refuses
# where a reading it has not read yet would answer definitely:
# `pieced_arc::PiecedArc::contact` refused an end in band
# where a piece placed the point on the arc. The rule is stated once, in
# `geom_core::ladder::climb`, which keeps what it passes over and ranks
# it. `escalation-discards.sh` sees the loop that drops a refusal; this
# gate sees the loop that returns one early. A new site reds until it
# says why its `?` is not a search's kept reading: most are, rightly, a
# reading every later one needs (a premise), or a loop with no answer to
# find (every element is needed, and the first refusal is as good as
# any).
#
# THE MARKER (`scripts/gates/README.md`, "What a census compares the tree
# against"): each site carries, on its line or on the comment lines above
# it in the same statement,
#
#     // question-mark: CLASS — WHY
#
# read by `site_markers.py` (the nearest marker the walk up from a site
# meets is the site's, so one marker covers every site of its statement
# below it). The CLASSES:
#   `not-a-search` every element is needed (a count, a sort, a fold, a
#                  walk), or the read is the premise of what follows;
#   `which`        the answer names which element holds (a vertex, a
#                  face, a crossing, a cut's owner), so an element read
#                  in band may be the true holder and refusing ahead of a
#                  later one is right (the `place_off` ruling, PR 6553);
#   `premise`      (a rung's only) each read a `?` stops is read only on
#                  what the reads before it placed, so the first refusal
#                  is the rung's own;
#   `hand-rolled`  a search or an identity that returns a refusal ahead
#                  of a later reading that could answer: debt, and the
#                  first line of WHY names the `work/` row that ports it.
# A loop's site takes `not-a-search`, `which` or `hand-rolled`; a rung's
# `premise` or `hand-rolled` (a rung whose later read is independent of
# an earlier one reads both before either refuses: the port). The gate
# reds on an unmarked site, a class its site does not take, an empty
# WHY, a `hand-rolled` WHY whose first line names no `work/` row, and a
# marker no site's walk reaches. There is no table and no count.
#
# THE SITES, each a line of the code view:
#   * a loop's: a line holding a call whose name starts `decide` and a
#     `)?` after it, inside any loop body.
#   * a callee's: a line holding a `?` on
#     a call that reads `band` and no `decide*(` call (a callee that
#     decides inside it), inside a loop whose outermost loop has an early
#     answering exit (a `break`, a `return` of a value other than
#     `Ok(())` or an error, or a `return` of anything that may carry
#     either: a binding or a field (`return found;`, `=> return yes,`,
#     `return self.yes;`), a method on one (`return hit.map(..)`,
#     `return self.hit.map(..)`), a call (`return wrap(hit);`), a tuple,
#     a deref (`*hit`), an index (`hit[0]`), a reference (`&hit`), a
#     negation (`-hit`, `!hit`), an array (`[hit]`), a block (`{ hit }`),
#     a `?` on a binding (`hit?`), a cast (`hit as T`), or a `match` or
#     `if`). A
#     lowercase call also reads an error helper (`return refuse(..)`) as
#     an exit, which counts more loops than answer early, never fewer. A loop with no such exit reads every element,
#     so a `?` in it refuses what every element needs.
#   * a rung's: a line inside a rung's
#     reader holding `)?` and a `decide*(` call, the word `band`, or the
#     name of a `let` closure that reads the band, at the line the reader
#     is written on (`escalation_rungs.py`). The calls read are those of the ladder's
#     entry points, each `pub fn climb*` in `geom_core::ladder`
#     (`gate_ladder_entry_points`), outside the ladder's own home. A
#     rung's reader is every closure in the call's arguments (its
#     parameters and return type skipped whole), every argument naming a
#     `let` closure bound earlier in the `fn`, every such closure a
#     reader calls by name, and, where a reader names a parameter of its
#     `fn`, the closure each direct caller passes for it. A port that moves a
#     loop's reads into one rung moves its `?`s out of every loop, so
#     the first two shapes no longer see them; this one does.
#
# WHAT IS READ: production sources (`crates/*/src`, less test-only mounts
# and `#[cfg(test)]` items), in the code view (comments and literals
# blanked). A loop is a `for`, `while` or `loop` whose header starts its
# line (after a label) or follows an `=` (`let x = loop {`), and ends its
# line with `{`.
#
# IT MATCHES NAMES, NOT DECISIONS: a call whose name holds `decide` is
# counted whether or not it is a band decision (`undecided(`,
# `strip_decided(`, `Rim::decided(` are), and the callee shape counts any
# fallible call that is handed the band. So some marked sites are no
# band decision, each marked as such, and the rest below are missed.
#
# WHAT IT CANNOT SEE, each a pass where an early return exists:
#   * a callee read in band whose line names no `band` (the band reached
#     through a context struct or a captured reader);
#   * a search whose answer leaves the loop by assignment rather than by
#     `return` or `break` (`found = Some(..)` read after the loop): its
#     callee `?`s are not counted. Those read at PR 6574 are listed, each
#     with its disposition, on
#     `work/onecopy/question-mark-ladders-the-gate-registered.md`;
#   * a decision whose call and `?` sit on different lines, but where the
#     `?` ends a `.map_err(..)` on the line after the call's
#     (`join_map_err` reads those two as one line): a call whose
#     arguments are split over lines is still missed;
#   * a loop written as an iterator chain (`try_for_each`, `map(…)
#     .collect::<Result<…>>()?`), or a header split over lines;
#   * a `?` ahead of a later read outside any loop and any rung (two
#     reads in sequence);
#   * inside a rung, a `?` on a bare binding (`s0?`, read after the
#     reads that could answer), a reader that is a `fn` (its own `?`s
#     are its premises), and a band reached by another name (`rd`);
#   * a reader passed down through two parameters (a caller that hands
#     on its own parameter): only the direct callers' closures are read;
#   * a `let` helper's `?` is a site at its own line and again at each
#     call to it that carries a `?`: each line carries a marker.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

RUNGS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/escalation_rungs.py"
MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"
MARKER="'// question-mark: CLASS — WHY'"
LOOP_CLASSES_RE='^(not-a-search|which|hand-rolled)$'
RUNG_CLASSES_RE='^(premise|hand-rolled)$'

# Records on stdin, `file:LINE:text`; prints the file of each line that
# holds a `decide*(…)?` inside a loop body. Brace depth is tracked per
# file over the code view, so a brace in a comment or literal is not
# counted.
# A loop header: `for`, `while` or `loop` starting its line (after a
# label), or a loop that is an expression (`let x = loop {`), ending its
# line with `{`.
LOOP_HEADER='(^[[:space:]]*([a-z_]+:[[:space:]]*)?(for[[:space:]]|while[[:space:]]|loop([[:space:]]|[{]))|=[[:space:]]*([a-z_]+:[[:space:]]*)?(for[[:space:]]|while[[:space:]]|loop([[:space:]]|[{])))'

in_loop_question_marks() {
  gate_record_awk -v HEADER="$LOOP_HEADER" '
    {
      if (!gate_record_split($0)) { next }
      if (GR_FILE != file) { file = GR_FILE; depth = 0; nloops = 0 }
      t = GR_TEXT
      if (nloops > 0 && t ~ /decide[a-z_]*[(]/ && t ~ /[)][?]/) print GR_FILE "\t" GR_LINE "\t" t
      if (t ~ HEADER && t ~ /[{][[:space:]]*$/) {
        loops[++nloops] = depth
      }
      opens = gsub(/[{]/, "{", t); closes = gsub(/[}]/, "}", t)
      depth += opens - closes
      while (nloops > 0 && depth <= loops[nloops]) nloops--
    }'
}

# Records on stdin; prints the file of each line, inside a loop body,
# that holds a `?` on a call reading `band` and no `decide*(` call (a
# callee that decides inside it), where the outermost loop around it
# has an early answering exit: a `return` of a value other than `Ok(())`
# or `Err(…)`, or a `break`. A loop with no such exit reads every
# element, so a `?` in it refuses what every element needs.
callee_question_marks() {
  gate_record_awk -v HEADER="$LOOP_HEADER" '
    function flush(   i, d, n, top, st, en, j, exits) {
      if (nl == 0) return
      d = 0; n = 0
      for (i = 1; i <= nl; i++) { outer[i] = 0 }
      for (i = 1; i <= nl; i++) {
        t = line[i]
        if (t ~ HEADER && t ~ /[{][[:space:]]*$/) { sd[++n] = d; sl[n] = i }
        d += gsub(/[{]/, "{", t) - gsub(/[}]/, "}", t)
        while (n > 0 && d <= sd[n]) {
          if (n == 1) {
            st = sl[1]; exits = 0
            for (j = st; j <= i; j++) {
              u = line[j]
              if (u ~ /(^|[^a-z_])break([^a-z_]|$)/) exits = 1
              if (u ~ /return[[:space:]]+(Some[(]|true|false|[A-Z][A-Za-z]*::|Ok[(])/ && u !~ /return[[:space:]]+Ok[(][(][)][)]/) exits = 1
              if (u ~ /return[[:space:]]+[a-z_][a-z0-9_.]*[[:space:]]*[;,]/) exits = 1
              if (u ~ /return[[:space:]]+[a-z_][a-z0-9_]*[.][a-z_][a-z0-9_]*[(]/) exits = 1
              if (u ~ /return[[:space:]]+([a-z_][a-z0-9_]*[(]|self[.]|[(]|[*]|(match|if)[[:space:]])/) exits = 1
              if (u ~ /return[[:space:]]+[a-z_][a-z0-9_.]*\[/) exits = 1
              if (u ~ /return[[:space:]]+([&!-]|\[|[{])/) exits = 1
              if (u ~ /return[[:space:]]+[a-z_][a-z0-9_.]*([?]|[[:space:]]+as[[:space:]])/) exits = 1
            }
            for (j = st; j <= i; j++) { outer[j] = exits ? 2 : 1 }
          }
          n--
        }
      }
      for (i = 1; i <= nl; i++) {
        t = line[i]
        if (outer[i] == 2 && t ~ /band/ && t ~ /[)][?]/ && t !~ /decide[a-z_]*[(]/) print cur "\t" ln[i] "\t" t
      }
      nl = 0
    }
    {
      if (!gate_record_split($0)) { next }
      if (GR_FILE != cur) { flush(); cur = GR_FILE }
      line[++nl] = GR_TEXT; ln[nl] = GR_LINE
    }
    END { flush() }'
}

# Records on stdin; the same records with a line that starts `.map_err(`
# read as the end of the line it continues, which is where its `?`
# belongs: `decide(..)` over `.map_err(|e| e.erased())?` is one site, at
# the call's line. The continuation's own record is left empty.
join_map_err() {
  gate_record_awk '
    function flush() { if (held) print file ":" at ":" text; for (i = 1; i <= blank; i++) print file ":" (at + i) ":"; held = 0; blank = 0 }
    {
      if (!gate_record_split($0)) { flush(); print; next }
      if (held && GR_FILE == file && GR_LINE == at + blank + 1 && GR_TEXT ~ /^[[:space:]]*[.]map_err[(]/) {
        t = GR_TEXT; sub(/^[[:space:]]+/, "", t); text = text t; blank++; next
      }
      flush(); file = GR_FILE; at = GR_LINE; text = GR_TEXT; held = 1
    }
    END { flush() }'
}

# Each kind's sites as `site_markers.py` SITES records: the file, the
# line, the word `?` (the site's line holds `)?`), its ordinal 1, the
# kind and the rung's `fn` key, and the line's text.
as_sites() {
  awk -F'\t' -v KIND="$1" '{ t = $3; gsub(/\t/, " ", t); print $1 "\t" $2 "\t?\t1\t" KIND "\t-\t" t }'
}

gate() {
  gate_require_crate_sources
  gate_production_sources
  gate_ladder_entry_points
  local lines=$GATE_VIEW_FILE.esc-lines joined=$GATE_VIEW_FILE.esc-joined sites=$GATE_VIEW_FILE.esc-sites files=$GATE_VIEW_FILE.esc-files
  local rungs
  local -a entries
  mapfile -t entries <<<"$GATE_LADDER_ENTRY_POINTS"
  printf '%s\n' "${GATE_PRODUCTION_FILES[@]}" > "$files"
  gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" > "$lines"
  join_map_err < "$lines" > "$joined"
  if ! rungs=$(python3 -I "$RUNGS" "${entries[@]}" < "$joined"); then
    gate_error "$(gate_name): the rung counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if ! grep -q '^DONE [0-9]' <<<"$rungs"; then
    gate_error "$(gate_name): the rung counter exited without its DONE line — it did not finish its census, which is not a pass"
    exit 1
  fi
  {
    in_loop_question_marks < "$joined" | as_sites loop
    callee_question_marks < "$joined" | as_sites callee
    sed -n 's/^HIT //p' <<<"$rungs" | awk -F'\t' '{
        n = split($2, at, ":"); t = $3; gsub(/\t/, " ", t)
        print substr($2, 1, length($2) - length(at[n]) - 1) "\t" at[n] "\t?\t1\trung\t" $1 "\t" t
      }'
  } | sort -u > "$sites"
  local marked status=0
  marked=$(python3 -I "$MARKERS" question-mark "$sites" "$lines" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  # One verdict per site without a marker or with a class its kind does
  # not take, per hand-rolled marker naming no `work/` row, and per
  # marker no site's walk reaches.
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' -v LOOP_RE="$LOOP_CLASSES_RE" -v RUNG_RE="$RUNG_CLASSES_RE" '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // question-mark: CLASS — WHY)"; next }
    NF >= 6 {
      site = $4 ": a ? in a " ($2 == "rung" ? "rung of " $3 : ($2 == "loop" ? "loop, on a decide call" : "search loop, on a callee reading the band"))
      ok = ($2 == "rung") ? RUNG_RE : LOOP_RE
      if ($5 == "-") print "UNMARKED " site
      else if ($5 !~ ok) print "CLASS " site ": class " $5 " (a " $2 " site takes " (($2 == "rung") ? "premise or hand-rolled" : "not-a-search, which or hand-rolled") ")"
      else if ($6 ~ /^[ \t]*$/) print "CLASS " site ": " $5 " with no reason"
      else if ($5 == "hand-rolled" && $6 !~ /work\//) print "CLASS " site ": hand-rolled names no work/ row that ports it"
    }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a ? returns a band reading early from a search loop or a climb's rung with no marker (above): port the loop to geom_core::ladder::climb (in a rung, read its independent conjuncts before any refuses), or mark the site $MARKER on its line or above it in the same statement, saying why its ? is not a search's kept reading"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a question-mark marker has a class its site does not take, no reason, or does not parse (above): it is $MARKER; a loop's class is not-a-search, which or hand-rolled, a rung's premise or hand-rolled, and a hand-rolled one names the work/ row that ports it"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a question-mark marker covers no counted ? (above; the walk up from every site stops before it, or its site is gone): remove it with the ? it was about, or move it into that site's statement"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every production ? on a band reading inside a search loop or a climb's rung is marked with why ($(wc -l < "$sites") sites)"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/scripts/gates"
  mkdir -p "$1/crates/geom-core/src"
  printf 'pub fn climb<I>(a: Answering, rungs: I, read: R) -> Climb {\n    climb_evidence(a, rungs, read)\n}\npub fn climb_evidence<I>(a: Answering, rungs: I, read: R) -> Climb {\n    loop {}\n}\n' \
    > "$1/crates/geom-core/src/ladder.rs"
}

# mark FILE TEXT MARKER: puts MARKER, a comment line, above each line of
# FILE that holds TEXT, at that line's indentation.
mark() {
  awk -v T="$2" -v M="$3" 'index($0, T) { match($0, /^ */); print substr($0, 1, RLENGTH) M } { print }' "$1" > "$1.marked"
  mv "$1.marked" "$1"
}

plant_rung_generic_closure() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Climb {\n    climb(Answering::Any, v.iter(), |x: Pair<f64, f64>| -> Rung<bool, E> {\n        let a = holds(*x, band)?;\n        Rung::holds(Ok(a), (), refusal)\n    })\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_types_named() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Climb {\n    climb::<T, _, _>(Answering::Any, v.iter(), |x: Pair<f64, f64>| -> Rung<bool, E> {\n        let a = holds(*x, band)?;\n        Rung::holds(Ok(a), (), refusal)\n    })\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_new_entry_point() {
  printf 'pub fn climb_differing<I>(rungs: I, read: R) -> Climb {\n    loop {}\n}\n' >> "$1/crates/geom-core/src/ladder.rs"
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Climb {\n    climb_differing(v.iter(), |x| Rung::holds(holds(*x, band)?, (), refusal))\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_no_entry_point() {
  printf 'pub fn read() {}\n' > "$1/crates/geom-core/src/ladder.rs"
}

plant_rung_parameter_reader() {
  mkdir -p "$1/crates/planted/src"
  printf 'fn walk<R>(v: &[f64], read: R) -> Climb {\n    climb(Answering::Any, v.iter(), |x| Rung::of_reading(read(*x)))\n}\npub fn g(v: &[f64], band: f64) -> Climb {\n    walk(v, |x| Ok(holds(x, band)? && more(x)))\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_parameter_marked() {
  plant_rung_parameter_reader "$1"
  mark "$1/crates/planted/src/lib.rs" 'walk(v, |x|' '// question-mark: premise — more reads only what holds placed'
}

plant_rung_two_parameters_down() {
  mkdir -p "$1/crates/planted/src"
  printf 'fn walk<R>(v: &[f64], read: R) -> Climb {\n    climb(Answering::Any, v.iter(), |x| Rung::of_reading(read(*x)))\n}\nfn hand<R>(v: &[f64], read: R) -> Climb {\n    walk(v, read)\n}\npub fn g(v: &[f64], band: f64) -> Climb {\n    hand(v, |x| Ok(holds(x, band)? && more(x)))\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_helper_counted_twice() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Climb {\n    let side = |x: f64| -> Result<bool, E> { Ok(decide_m(x, band)? == Sign::Zero) };\n    climb(Answering::Any, v.iter(), |x| Rung::holds(Ok(side(*x)?), (), refusal))\n}\n' \
    > "$1/crates/planted/src/lib.rs"
  mark "$1/crates/planted/src/lib.rs" 'decide_m(x, band)?' '// question-mark: premise — the side is the sign the rung reads'
  mark "$1/crates/planted/src/lib.rs" 'side(*x)?' '// question-mark: premise — the side is the sign the rung reads'
}

plant_rung_closure() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Climb {\n    climb(Answering::Any, v.iter(), |x| {\n        let a = holds(*x, band)?;\n        Rung::holds(Ok(a), (), refusal)\n    })\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_let_reader() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn g(v: &[f64], band: f64) -> Climb {\n    let side = |x: f64| decide_m(x, band);\n    let pair = |x: &f64| -> Result<bool, ()> {\n        let (s0, s1) = (side(*x)?, side(-*x)?);\n        Ok(s0 == s1)\n    };\n    climb(Answering::Any, v.iter(), |x| Rung::holds(pair(x), (), refusal))\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_rung_marked() {
  plant_rung_closure "$1"
  mark "$1/crates/planted/src/lib.rs" 'let a = holds' '// question-mark: premise — the rung reads nothing after it'
}

plant_rung_which() {
  plant_rung_closure "$1"
  mark "$1/crates/planted/src/lib.rs" 'let a = holds' '// question-mark: which — a loop'"'"'s class, not a rung'"'"'s'
}

plant_rung_read_before_refusing() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn g(v: &[f64], band: f64) -> Climb {\n    let side = |x: f64| decide_m(x, band);\n    climb(Answering::Any, v.iter(), |x| {\n        let (s0, s1) = (side(*x), side(-*x));\n        Rung::holds(Ok(s0? == s1?), (), refusal)\n    })\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_in_a_search() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<bool, ()> {\n    for x in v {\n        if holds(*x, band)? {\n            return Ok(true);\n        }\n    }\n    Ok(false)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_returning_a_binding() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<Option<f64>, ()> {\n    for x in v {\n        let found = pick(*x, band)?;\n        if found.is_some() {\n            return found;\n        }\n    }\n    Ok(None)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_returning_a_method() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<Option<f64>, ()> {\n    for x in v {\n        let hit = pick(*x, band)?;\n        if hit.is_some() {\n            return hit.map(Some);\n        }\n    }\n    Ok(None)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_returning_a_call() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<Option<f64>, ()> {\n    for x in v {\n        let hit = pick(*x, band)?;\n        if hit > 0.0 {\n            return wrap(hit);\n        }\n    }\n    Ok(None)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_returning_a_reference() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<Option<f64>, ()> {\n    for x in v {\n        let hit = pick(*x, band)?;\n        if hit > 0.0 {\n            return &hit;\n        }\n    }\n    Ok(None)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_returning_a_question_mark() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<Option<f64>, ()> {\n    for x in v {\n        let hit = pick(*x, band)?;\n        if hit.is_ok() {\n            return hit?;\n        }\n    }\n    Ok(None)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_callee_in_a_fold() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<f64, ()> {\n    let mut s = 0.0;\n    for x in v {\n        s += read(*x, band)?;\n    }\n    Ok(s)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_an_expression_loop() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(mut x: f64) -> Result<f64, ()> {\n    let y = loop {\n        if decide(x)? {\n            break x;\n        }\n        x += 1.0;\n    };\n    Ok(y)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_unregistered() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64]) -> Result<bool, ()> {\n    for x in v {\n        if decide(*x)? {\n            return Ok(true);\n        }\n    }\n    Ok(false)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_outside_a_loop() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(x: f64) -> Result<bool, ()> {\n    let a = decide(x)?;\n    for _ in 0..1 {\n    }\n    Ok(a && decide(x)?)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_while_loop() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(mut x: f64) -> Result<(), ()> {\n    while x > 0.0 {\n        x -= decide_step(x)?;\n    }\n    Ok(())\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_stale_marker() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(x: f64) -> f64 {\n    // question-mark: which — a site that went\n    x + 1.0\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_marked() {
  plant_unregistered "$1"
  mark "$1/crates/planted/src/lib.rs" 'if decide' '// question-mark: which — the first x that decides is the one asked for'
}

plant_marked_on_its_line() {
  plant_unregistered "$1"
  sed -i 's|if decide(\*x)? {|& // question-mark: not-a-search — every x is needed|' "$1/crates/planted/src/lib.rs"
}

plant_unknown_class() {
  plant_unregistered "$1"
  mark "$1/crates/planted/src/lib.rs" 'if decide' '// question-mark: fine — no such class'
}

plant_no_reason() {
  plant_unregistered "$1"
  mark "$1/crates/planted/src/lib.rs" 'if decide' '// question-mark: which'
}

plant_question_mark_on_the_next_line() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64], band: f64) -> Result<bool, E> {\n    for x in v {\n        let sign = decide(Read::A, *x, band)\n            .map_err(|e| e.erased())?;\n        if sign == Sign::Zero {\n            return Ok(true);\n        }\n    }\n    Ok(false)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_question_mark_on_the_next_line_marked() {
  plant_question_mark_on_the_next_line "$1"
  mark "$1/crates/planted/src/lib.rs" 'decide(Read::A' '// question-mark: which — the element names its answer'
}

plant_hand_rolled_naming_no_row() {
  plant_unregistered "$1"
  mark "$1/crates/planted/src/lib.rs" 'if decide' '// question-mark: hand-rolled — to be ported some day'
}

plant_hand_rolled_naming_its_row() {
  plant_unregistered "$1"
  mark "$1/crates/planted/src/lib.rs" 'if decide' '// question-mark: hand-rolled — work/planted/port-the-search.md'
}

plant_marker_above_the_statement_before() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn f(v: &[f64]) -> Result<bool, ()> {\n    for x in v {\n        // question-mark: which — read too far up\n        let y = *x;\n        if decide(y)? {\n            return Ok(true);\n        }\n    }\n    Ok(false)\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows {\n    fn f(v: &[f64]) -> Result<(), ()> {\n        for x in v {\n            decide(*x)?;\n        }\n        Ok(())\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="with no marker"
  gate_selftest_clean
  gate_selftest_case "$want" plant_unregistered
  gate_selftest_case "$want" plant_in_a_while_loop
  gate_selftest_case "$want" plant_question_mark_on_the_next_line
  gate_selftest_passes "a marked site whose ? is on the next line" plant_question_mark_on_the_next_line_marked
  gate_selftest_case "$want" plant_callee_in_a_search
  gate_selftest_case "$want" plant_in_an_expression_loop
  gate_selftest_case "$want" plant_callee_returning_a_binding
  gate_selftest_case "$want" plant_callee_returning_a_method
  gate_selftest_case "$want" plant_callee_returning_a_call
  gate_selftest_case "$want" plant_callee_returning_a_reference
  gate_selftest_case "$want" plant_callee_returning_a_question_mark
  gate_selftest_case --also "covers no counted" "$want" plant_marker_above_the_statement_before
  gate_selftest_case "covers no counted" plant_stale_marker
  local class="has a class its site does not take"
  gate_selftest_case "$class" plant_unknown_class
  gate_selftest_case "$class" plant_no_reason
  gate_selftest_case "$class" plant_hand_rolled_naming_no_row
  gate_selftest_case "$class" plant_rung_which
  gate_selftest_passes "a callee read in a loop that answers nothing early" plant_callee_in_a_fold
  gate_selftest_passes "a marked site" plant_marked
  gate_selftest_passes "a site marked on its own line" plant_marked_on_its_line
  gate_selftest_passes "a hand-rolled site naming its row" plant_hand_rolled_naming_its_row
  gate_selftest_passes "a ? outside any loop" plant_outside_a_loop
  gate_selftest_passes "a site inside a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_case "$want" plant_rung_closure
  gate_selftest_case "$want" plant_rung_let_reader
  gate_selftest_passes "a marked rung" plant_rung_marked
  gate_selftest_passes "a rung that reads both ends before either refuses" plant_rung_read_before_refusing
  gate_selftest_case "$want" plant_rung_generic_closure
  gate_selftest_case "$want" plant_rung_types_named
  gate_selftest_case "$want" plant_rung_new_entry_point
  gate_selftest_case "$want" plant_rung_parameter_reader
  gate_selftest_case "declares no" plant_rung_no_entry_point
  gate_selftest_passes "a parameter reader marked at its caller" plant_rung_parameter_marked
  gate_selftest_passes "a reader two parameters down (a documented miss)" plant_rung_two_parameters_down
  gate_selftest_passes "a let helper marked at its line and its call (a documented double count)" plant_rung_helper_counted_twice
  gate_selftest_without_tool python3 "the rung counter failed"
  gate_selftest_with_broken_tool python3 "without its DONE line" '"$GATE_REAL_TOOL" "$@" | sed "/^DONE/d"'
  printf '%s selftest OK: passes a clean tree, a marked site (above it or on its line), a hand-rolled one naming its row, one outside any loop and one in a test module; fires on an unmarked site in a for, a while or an expression loop body, on a callee read in band inside a loop that answers early (by a value, a binding, a method on one, a call, a reference or a ?), on a marker over the statement before its site, a marker with no site, an unknown class, no reason, a hand-rolled marker naming no row and a loop class on a rung; passes a callee read in a loop that answers nothing early; fires on an unmarked ? in a rung closure or in a let closure a rung reads through, a closure whose types hold a generic comma, a call of an entry point the ladder just added, and a reader passed through a parameter, passes a marked rung, one that reads every end before refusing, a parameter reader marked at its caller, and the documented miss and double count, and fails loud when the ladder names no entry point or the rung counter fails or stops short\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
