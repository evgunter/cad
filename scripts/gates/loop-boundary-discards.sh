#!/usr/bin/env bash
# loop-boundary-discards.sh — every place a `LoopBoundary` value is
# thrown away carries a marker at its site, `// loop-discard: CLASS —
# WHY`, saying whether the arm that asks the same question has been
# named. ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE INVARIANT. A `continue` carrying a paragraph of justification and
# a `continue` carrying none are the same six characters. The paragraph
# is the bar this repo sets for a deferral — *it names the arm that asks
# the SAME question about the SAME pair* — and prose is not an
# instrument: nothing in CI could tell the two apart, so the same defect
# was found four times by four people reading the code. This gate makes
# the difference a fact CI holds: every discard carries a marker, and
# the marker says whether the arm has been named.
#
# DERIVED, AND MARKED WHERE IT STANDS (the census rule,
# `scripts/gates/README.md`). The population is read out of the tree on
# every run, and each site's disposition is written at the site, not in
# a stored register: a new discard reds until its marker is written
# beside it, and a marker whose discard went away is stale and reds.
#
# WHAT COUNTS AS A DISCARD, and both halves are mechanical rather than a
# judgement embedded in a matcher:
#
#   * THE LET-ELSE FORM. `let LoopBoundary::Cycle { first } = … else {
#     continue };`, and the same wrapped in one layer of pattern (`let
#     Some(LoopBoundary::Cycle { first }) = … else { … }`). The else
#     branch is reached by the OTHER variant, which it never names.
#     Every let-else over this enum is therefore a discard site; there
#     is nothing to decide.
#   * THE MATCH-ARM FORM. `LoopBoundary::Empty { .. } => {}`, `=>
#     continue`, `=> return …`. The tell is a pattern that BINDS
#     NOTHING — `{ .. }`, `{ first: _ }`, `{ vertex: _lone }` (an
#     underscore-prefixed binding is the lint's own spelling for
#     discarded) — so whatever the arm does, it does not look at the
#     value. An arm that binds cannot be a discard: an unused binding is
#     an `unused_variables` warning and this workspace builds with
#     `-D warnings`, so the binding is used or the tree does not
#     compile. Or-patterns of such arms count too.
#
# The branch must CONTINUE THE COMPUTATION — `continue`, `break`,
# `return` — because that is what a deferral does. An arm that aborts
# (`panic!`, `unreachable!`, `todo!`) cannot produce a wrong answer,
# only a loud stop, so it is not in the class and is not counted.
#
# THE MARKER is read by `site_markers.py`: on the site's line or on the
# comment lines above it in the same statement, the nearest one wins. A
# discard's site is the line its pattern starts on — the `let` of a
# let-else, the arm of a match. Its two classes:
#
#   audited     REASON names the arm that asks the same question about
#               the same pair, or says why the discarded variant is
#               answered (refused by name, holds nothing to read).
#   unaudited   the discard is recorded and the question is open; a
#               debt, not a pass.
#
# THE GATE READS NEITHER REASON — it verifies that the marker exists,
# that its class is one of the two and that it has a reason, not that
# the sentence is true; a reviewer does that, with the marker in the
# diff. One marker covers one statement: a second discard in another
# statement below it is unmarked, so a new deferral cannot inherit an
# audited disposition. An unmarked site is reported with the `fn` that
# encloses it — the innermost one whose brace is still open at the
# site, so a helper `fn` declared and closed earlier in the same body
# cannot claim it.
#
# THE REDS: a live discard with no marker; a marker of another class or
# with no reason; a marker whose walk meets no discard.
#
# WHAT THE MATCHER CANNOT SEE, measured rather than asserted, and with
# the direction of each error:
#
#   * A DISCARD SPLIT OVER MORE CODE LINES THAN THE WINDOW — an
#     UNDER-count. The reader is fed `--window $WINDOW`. Measured on
#     this tree, the same matcher returns 60 sites at window 4, 78 at 6,
#     79 at 8 and 80 from window 10 out to 32. The flat tail is the
#     evidence that 16 clears the tree with margin; re-running the sweep
#     is how a taker checks it rather than trusting this paragraph.
#   * `if let …` AND `while let …` — an UNDER-count, and the largest
#     one: `if let LoopBoundary::Cycle { first } = … { … }` skips the
#     `Empty` case with no else branch to read at all. Three live sites
#     (`review_m0_pr7.rs`, `iso.rs`, `review_m1_pr4.rs`), all test
#     helpers today. Matching them needs the arm the source does not
#     write, which is a different instrument.
#   * A NO-BINDING ARM THAT PRODUCES A VALUE rather than transferring
#     control — `=> None`, `=> Err(…)`, `=> true`. Six live no-binding
#     arms are neither empty nor a control transfer: five produce a
#     value, one panics (and a panic is out of scope above). An
#     UNDER-count, and deliberate: the class is a deferral, and an arm
#     whose value flows on is a decision its caller consumes.
#   * A `;` INSIDE THE SCRUTINEE (`let … = [x; 3] else`), a TUPLE
#     let-else, and a match arm that does not start its own source line
#     — all UNDER-counts; none occurs.
#   * A DISCARD INSIDE A CLOSURE is reported with the enclosing `fn`,
#     because a closure is not an item and the reader has no name for
#     it; its marker sits at its own line like any other.
#   * `macro_rules!` BODIES AND `include!`d TEXT, which `lib.sh`'s
#     reader does not expand. `#[cfg(test)]` items INSIDE a scanned
#     file are skipped, so a discard in an inline test module is not
#     counted. A whole FILE mounted only under `#[cfg(test)]`
#     (`review_d18.rs`) is still scanned, because the gate reads every
#     crate source rather than `gate_production_sources`' narrowed list,
#     and a discard there is marked like any other.
#   * `Self::(Cycle|Empty) { … }` IS MATCHED, for an `impl LoopBoundary`
#     that writes its own variants that way. The cost is the one
#     OVER-count here: another enum with a struct variant named `Cycle`
#     or `Empty`, matched through `Self::` and discarded, would be
#     counted. None exists; it would arrive as an unmarked site, not
#     as a silent pass.
#
# `BoundaryMember::(Isolated|Edge)` IS MATCHED: it is the same boundary
# a member at a time (`FaceView::boundary`), so a let-else on
# `Edge` or a no-binding `Isolated` arm discards a lone-vertex loop
# exactly as one on `Cycle` or `Empty` does.
#
# OUT OF SCOPE BY DEFINITION, so absent rather than missed: a `continue`
# taken for a different reason (an arena miss), the same class over any
# other enum, and the aborting branches named above.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# Code lines joined into one record. See the measurement in the header.
WINDOW=16
MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

# The matchers, in one place. Anchored at the start of a record, because
# a discard is a construct that BEGINS at its site: a pattern free to
# match mid-record would read a `LoopBoundary::Cycle {` several lines
# into a window as a site of its own. `ANCHOR_RE` is that same head
# matched over the LINE view, where it marks the lines a site can start
# at and the enclosing `fn` open at each of them.
#
# NO BACKSLASH APPEARS IN THEM, and that is not a style choice. A
# metacharacter is written as a one-member bracket expression (`[{]`,
# `[(]`, `[|]`, `[.]`) because a backslashed one has to survive TWO
# escape passes to reach the matcher intact — bash's, and awk's own
# processing of a `-v` assignment — and it did not: `-v RE='…\(…'`
# handed awk `(` and the ERE came out unbalanced. mawk shrugged and
# matched; the hosted runner's awk warned on every `\(` and then died
# on the unmatched one, so the gate's own clean fixture failed there
# and passed here. `bit-identity-debug-only.sh`'s header names the same
# hazard. The regexes reach awk through ENVIRON below, which does no
# escape processing at all, and a bracket expression is then correct
# under either route and under every awk.
PATH_PREFIX='([A-Za-z_][A-Za-z0-9_]*::)*'
NO_BINDING='([{] *([.][.]|[A-Za-z_][A-Za-z0-9_]* *: *_[A-Za-z0-9_]*) *[}]|[(] *_[A-Za-z0-9_]* *[)])'
DEFER='(continue|break|return)([^A-Za-z0-9_]|$)'

# THE MIRRORS OF A LOOP'S BOUNDARY ARE READ, NOT SPELLED. A type that
# carries a loop's shapes under its own names (`live.rs`'s
# `UncheckedLoop`, the unchecked boundary walk's loop) discards a
# `LoopBoundary` value as surely as a match on `LoopBoundary` does. Such
# a type says so in its own doc comment with the marker
# `[loop-boundary-mirror]`, and the gate finds every enum declared under
# that marker in the scanned tree and reads its variants off the
# declaration: a mirror is matched the day it is declared, and a variant
# the day it is added. A tree that declares none (a fixture) matches the
# two spelled enums. A tuple variant's pattern `(..)` is matched beside a
# struct's `{..}`.
#
# Blind spot, named: a mirror declared WITHOUT the marker. The gate
# cannot tell a type that mirrors a loop's boundary from any other enum
# of two variants by its shape alone; the marker is the declaration's
# promise, and a reviewer reads it.
#
# It also sets `SPELLED`, the words the files to read are found by
# (`gate_files_spelling`): `match_enum` adds a pattern and what each text
# it takes spells together. A `LoopBoundary` pattern is found by its
# variant, which `Self::` has too, so the enum's own name adds no file.
match_enum() {
  ENUM="${ENUM:+$ENUM|}$1"
  SPELLED="${SPELLED:+$SPELLED|}$2"
}
gate_build_matchers() {
  local name variants marked=()
  ENUM='' SPELLED=''
  match_enum "(${PATH_PREFIX}LoopBoundary|Self)::(Cycle|Empty)" 'Cycle|Empty'
  match_enum "${PATH_PREFIX}BoundaryMember::(Isolated|Edge)" BoundaryMember
  mapfile -t marked < <(gate_grep -lF '[loop-boundary-mirror]' "${GATE_SOURCE_FILES[@]}")
  # Each marked enum's name and variants, `name|v1|v2…` a line: a doc or
  # attribute run holding the marker, then the `enum` line it heads.
  while IFS= read -r name; do
    [ -n "$name" ] || continue
    variants=${name#*|}
    name=${name%%|*}
    [ -n "$variants" ] || continue
    match_enum "${PATH_PREFIX}${name}::(${variants})" "$name"
  done < <([ "${#marked[@]}" -eq 0 ] || awk '
    /^[[:space:]]*([/][/]|#[[])/ { if (index($0, "[loop-boundary-mirror]")) marked = 1; next }
    marked && match($0, /enum [A-Z][A-Za-z0-9_]*/) {
      name = substr($0, RSTART + 5, RLENGTH - 5); inside = 1; vs = ""; marked = 0; next
    }
    { if (!inside) marked = 0 }
    inside && /^[[:space:]]*}/ { print name "|" vs; inside = 0; next }
    inside && match($0, /^[[:space:]]*[A-Z][A-Za-z0-9_]*[[:space:]]*[({,]/) {
      v = substr($0, RSTART, RLENGTH); gsub(/[^A-Za-z0-9_]/, "", v)
      vs = (vs == "" ? v : vs "|" v)
    }' "${marked[@]}" 2>/dev/null | sort -u)
  ENUM="($ENUM)"
  local pat="${ENUM} ?([{][^;{}]*[}]|[(][^;()]*[)])"
  LET_RE="^let (${pat}|[A-Za-z_][A-Za-z0-9_:]*[(]${pat}[)]) = [^;]*else *[{] *${DEFER}"
  # An arm's pattern, bare or under one layer of wrapping (`Ok(…)`,
  # `Some(…)`, `Err(…)`), as the let-else form reads it.
  local arm="(${ENUM} ?${NO_BINDING}|[A-Za-z_][A-Za-z0-9_:]*[(]${ENUM} ?${NO_BINDING}[)])"
  ARM_RE="^${arm}( *[|] *${arm})*( if [^;{}]*)? => ([{] *[}]|[{] *${DEFER}|${DEFER})"
  ANCHOR_RE="^(let )?([A-Za-z_][A-Za-z0-9_:]*[(])?${ENUM} ?[{(]"
}

gate() {
  gate_require_crate_sources
  local lineview winview report
  # The two views go through files, not shell variables: the window view
  # is hundreds of megabytes, and holding it in the shell was most of
  # this gate's time.
  lineview=$GATE_VIEW_FILE.lines; winview=$GATE_VIEW_FILE.windows
  local sites=$GATE_VIEW_FILE.discard-sites files=$GATE_VIEW_FILE.discard-files
  # THE READER'S STATUS IS CHECKED, not inherited. `lib.sh` says a
  # matcher that did not run is not a clean scan; this gate reads
  # through awk rather than grep, so `gate_grep`'s marker cannot speak
  # for it and the check is written here instead.
  gate_build_matchers
  local -a spelled=()
  mapfile -t spelled < <(gate_files_spelling "$SPELLED" "${GATE_SOURCE_FILES[@]}")
  if ! (gate_rust_code --skip-cfg-test ${spelled[@]+"${spelled[@]}"}) > "$lineview"; then
    gate_error "$(gate_name): the shared Rust reader could not build the code-only line view, so what it did not match is unknown — that is not a pass"
    exit 1
  fi
  if ! (gate_rust_code --skip-cfg-test --window "$WINDOW" ${spelled[@]+"${spelled[@]}"}) > "$winview"; then
    gate_error "$(gate_name): the shared Rust reader could not build the code-only window view, so what it did not match is unknown — that is not a pass"
    exit 1
  fi
  if [ "${#spelled[@]}" -gt 0 ] && { [ ! -s "$lineview" ] || [ ! -s "$winview" ]; }; then
    gate_error "$(gate_name): the shared Rust reader returned NOTHING over ${#spelled[@]} source file(s) — the scan decided nothing, which is not a pass"
    exit 1
  fi
  export LBD_ANCHOR="$ANCHOR_RE" LBD_LET="$LET_RE" LBD_ARM="$ARM_RE"
  if ! report=$({ cat "$lineview"; printf '===\n'; cat "$winview"; } \
    | gate_record_awk '
      BEGIN {
        ANCHOR = ENVIRON["LBD_ANCHOR"]
        LETRE = ENVIRON["LBD_LET"]
        ARMRE = ENVIRON["LBD_ARM"]
      }
      /^===$/ { phase++; next }
      {
        # WHERE THE FILE COLUMN ENDS comes from `gate_record_split`
        # (lib.sh, section THE COLUMNS OF A RECORD; no apostrophe may
        # appear in this program, which is itself single-quoted, so
        # possessives are written around). This reader keys a discard on
        # `file ":" line` and its enclosing-fn state on `file` alone, so
        # a FILE column read to the first colon gave two files one key,
        # and the brace depth of one decided the enclosing fn of the
        # next.
        if (!gate_record_split($0)) next
        file = GR_FILE; line = GR_LINE + 0; txt = GR_TEXT
      }
      # THE ENCLOSING fn, not the nearest preceding one, which the
      # report names beside an unmarked site. A `fn` declared and closed
      # inside another body — a local helper, a method in a local `impl`
      # — is not the enclosing item of anything after its closing brace.
      # So the braces are counted and the innermost `fn` still open at
      # the site is the answer. A `;` ends a bodiless declaration only
      # outside the signature brackets: the `;` of an array type in a
      # parameter or return type (`[T; 2]`) sits inside a `[` the
      # signature opened, so `sig` counts the `(`/`[` nesting since the
      # `fn` and a `;` clears the pending name only at zero.
      phase == 0 {
        if (file != curfile) { curfile = file; depth = 0; pending = ""; nfn = 0; sig = 0 }
        bare = txt; sub(/^[ \t]+/, "", bare)
        if (bare ~ ANCHOR) at[file ":" line] = (nfn > 0) ? fname[nfn] : "(no enclosing fn)"
        if (match(txt, /(^|[^A-Za-z0-9_])fn [A-Za-z_][A-Za-z0-9_]*/)) {
          s = substr(txt, RSTART, RLENGTH); sub(/^[^f]*fn /, "", s); pending = s; sig = 0
        }
        n = length(txt)
        for (k = 1; k <= n; k++) {
          c = substr(txt, k, 1)
          if (c == "{") {
            depth++
            if (pending != "") { nfn++; fname[nfn] = pending; fdepth[nfn] = depth; pending = "" }
          } else if (c == "}") {
            if (nfn > 0 && fdepth[nfn] == depth) nfn--
            depth--
          } else if (c == "(" || c == "[") { if (pending != "") sig++
          } else if (c == ")" || c == "]") { if (pending != "") sig--
          } else if (c == ";") { if (sig <= 0) pending = "" }
        }
        next
      }
      {
        sub(/^ /, "", txt)
        if (!(txt ~ LETRE || txt ~ ARMRE)) next
        # The enclosing `fn`, read at the line the window starts on. A
        # window starts on a CODE line and its first component is the
        # text of that line, so a record matching above has a site
        # there and `at[]` names its item.
        item = at[file ":" line]
        if (item == "") item = "(no enclosing fn)"
        head = txt
        if (txt ~ LETRE) {
          if (match(txt, /else *[{] *[A-Za-z_]*/)) head = substr(txt, 1, RSTART + RLENGTH - 1)
        } else {
          if (match(txt, /=> *[{]? *[A-Za-z_]*/)) head = substr(txt, 1, RSTART + RLENGTH - 1)
        }
        # The word `site_markers.py` finds the site line by: the variant
        # the pattern names, the first `::Name` before its `{` or `(`.
        word = ""
        if (match(head, /::[A-Za-z_][A-Za-z0-9_]* ?[{(]/)) {
          word = substr(head, RSTART + 2, RLENGTH - 2); sub(/ ?[{(]$/, "", word)
        }
        if (word == "") word = "LoopBoundary"
        gsub(/\t/, " ", head)
        print file "\t" line "\t" word "\t1\t" item "\t" head
      }
    '); then
    gate_error "$(gate_name): the discard reader could not run, so nothing about the tree was decided — that is not a pass"
    exit 1
  fi
  printf '%s\n' "$report" | sed '/^$/d' > "$sites"
  printf '%s\n' "${GATE_SOURCE_FILES[@]}" > "$files"
  local total marked status=0
  total=$(wc -l < "$sites" | tr -d ' ')
  marked=$(python3 -I "$MARKERS" loop-discard "$sites" "$lineview" "$files") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the marker walk (site_markers.py)" "$status" "What it did not read is unknown."
  local verdicts
  verdicts=$(printf '%s\n' "$marked" | awk -F'\t' '
    /^STALE / { print; next }
    /^MALFORMED / { print "CLASS " substr($0, 11) " (not // loop-discard: CLASS — WHY)"; next }
    # path, the enclosing fn, FILE:LINE, CLASS, REASON
    NF >= 4 {
      if ($4 == "-") print "UNMARKED " $3 " in " $2
      else if ($4 != "audited" && $4 != "unaudited") print "CLASS " $3 ": `" $4 "` is not a class (audited or unaudited)"
      else if ($5 ~ /^[ \t]*$/) print "CLASS " $3 ": " $4 " with no reason"
      else if ($4 == "audited") aud++
      else un++
    }
    END { print "COUNT " aud + 0 " " un + 0 }' | sort -u)
  local failed=0
  if grep -q '^UNMARKED ' <<<"$verdicts"; then
    grep '^UNMARKED ' <<<"$verdicts"
    gate_error "a LoopBoundary discard carries no marker (above) — write '// loop-discard: unaudited — WHY' on the line above it, or '// loop-discard: audited — <the arm that asks the same question about the same pair>' if you are auditing it now"
    failed=1
  fi
  if grep -q '^CLASS ' <<<"$verdicts"; then
    grep '^CLASS ' <<<"$verdicts"
    gate_error "a loop-discard marker has a class that is neither audited nor unaudited, no reason, or does not parse (above)"
    failed=1
  fi
  if grep -q '^STALE ' <<<"$verdicts"; then
    grep '^STALE ' <<<"$verdicts"
    gate_error "a loop-discard marker covers no discard (above; the walk up from every site stops before it, or its site is gone): remove it with the discard it was about"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  local counts
  counts=$(sed -n 's/^COUNT //p' <<<"$verdicts")
  gate_ok "$total LoopBoundary discard(s) the matcher sees, each marked at its site (${counts% *} audited, ${counts#* } unaudited)"
}

# --- THE FIXTURE ------------------------------------------------------
#
# THE PLANTED SPELLING CYCLES through every form the two matchers
# accept, so the clean fixture is where each one is shown to be READ
# (and its marker found), and the firing planters below show them FIRE.
# Every planted site sits under a COMMENT-ONLY LINE as well as its
# marker: a line carrying no code is not a record, and a reader that
# emitted one would start a window at the comment and count a site twice
# — the second copy unmarked, so the clean fixture reds.
#
# `PLANT_MARKER`, when set, is the marker text written on the line
# directly above the planted site (`audited — …`); empty plants the site
# unmarked.
PLANT_MARKER=
mk() {
  [ -n "$PLANT_MARKER" ] && printf '%s// loop-discard: %s\n' "$1" "$PLANT_MARKER"
  return 0
}
gate_plant_site() {
  local file=$1 item=$2 form=$3 frag=${4-}
  {
    printf 'fn %s() {\n' "$item"
    printf '    for lk in loops {\n'
    printf '        // a comment-only line, which is not a record at all\n'
    case "$form" in
      wrapped-continue)
        mk '        '
        printf '        let LoopBoundary::Cycle { first } = body\n'
        printf '            .get_loop(lk)\n'
        printf '            .ok_or_else(corrupt)?\n'
        printf '            .boundary\n'
        printf '        else {\n'
        printf '            continue;\n'
        printf '        };\n'
        printf '        use_it(first);\n' ;;
      wrapped-return)
        mk '        '
        printf '        let LoopBoundary::Cycle { first } = body\n'
        printf '            .get_loop(lk)\n'
        printf '            .ok_or_else(corrupt)?\n'
        printf '            .boundary\n'
        printf '        else {\n'
        printf '            return false;\n'
        printf '        };\n'
        printf '        use_it(first);\n' ;;
      oneline)
        mk '        '
        printf '        let LoopBoundary::Cycle { first } = lp.boundary else { continue; };\n'
        printf '        use_it(first);\n' ;;
      nested)
        mk '        '
        printf '        let Some(LoopBoundary::Cycle { first }) = body.get_loop(lk).map(|l| l.boundary) else { return Vec::new(); };\n'
        printf '        use_it(first);\n' ;;
      no-space)
        mk '        '
        printf '        let crate::entity::LoopBoundary::Empty { vertex } = lp.boundary else{break;};\n'
        printf '        use_it(vertex);\n' ;;
      arm-dotdot)
        printf '        match lp.boundary {\n'
        mk '        '
        printf '        LoopBoundary::Empty { .. } => continue,\n'
        printf '        LoopBoundary::Cycle { first } => use_it(first),\n'
        printf '        }\n' ;;
      arm-underscore)
        printf '        match lp.boundary {\n'
        mk '        '
        printf '        LoopBoundary::Cycle { first: _ } => return None,\n'
        printf '        LoopBoundary::Empty { vertex } => use_it(vertex),\n'
        printf '        }\n' ;;
      arm-named-underscore)
        printf '        match lp.boundary {\n'
        mk '        '
        printf '        topo::LoopBoundary::Empty { vertex: _lone } => {}\n'
        printf '        topo::LoopBoundary::Cycle { first } => use_it(first),\n'
        printf '        }\n' ;;
      arm-or-pattern)
        printf '        match lp.boundary {\n'
        mk '        '
        printf '        LoopBoundary::Empty { .. } | LoopBoundary::Cycle { .. } => continue,\n'
        printf '        }\n' ;;
      arm-self)
        printf '        match self {\n'
        mk '        '
        printf '        Self::Empty { .. } => break,\n'
        printf '        Self::Cycle { first } => use_it(first),\n'
        printf '        }\n' ;;
      mirror-let)
        # A let-else over a mirror of the boundary (`UncheckedLoop`),
        # whose declaration `gate_plant_mirror` writes beside it.
        mk '        '
        printf '        let UncheckedLoop::Cycle(cycle) = read else { return Err(lk); };\n'
        printf '        use_it(cycle);\n' ;;
      wrapped-arm)
        # An arm under one layer of wrapping, the way a walk that yields
        # `Result<UncheckedLoop, _>` is matched.
        printf '        match read {\n'
        mk '        '
        printf '        Ok(UncheckedLoop::Lone(_)) => continue,\n'
        printf '        other => use_it(other),\n'
        printf '        }\n' ;;
      mirror-arm)
        # An arm on a mirror variant only the planted declaration names:
        # the matcher reads it off the declaration, never a spelled list.
        printf '        match read {\n'
        mk '        '
        printf '        UncheckedLoop::Torn(_) => continue,\n'
        printf '        other => use_it(other),\n'
        printf '        }\n' ;;
      arm-fragment)
        # An arm whose pattern is given (`<pattern> => return`),
        # planted verbatim.
        printf '        match lp.boundary {\n'
        mk '        '
        printf '        %s false,\n' "$frag"
        printf '        other => use_it(other),\n'
        printf '        }\n' ;;
    esac
    printf '    }\n'
    printf '}\n'
  } >> "$file"
}

# The forms the clean fixture plants, every one under a marker.
GATE_PLANT_FORMS=(wrapped-continue oneline nested no-space arm-dotdot
  arm-underscore arm-named-underscore arm-or-pattern arm-self wrapped-return
  mirror-let wrapped-arm mirror-arm)

# The declaration of the boundary's mirror, which the matcher reads its
# variants from (`gate_build_matchers`); `Torn` is a variant no spelled
# list carries.
gate_plant_mirror() {
  printf '/// A mirror of a loop boundary: [loop-boundary-mirror]\n#[derive(Clone)]\npub(crate) enum UncheckedLoop {\n    Lone(VertexKey),\n    Cycle(Vec<HalfEdgeKey>),\n    Torn(LoopKey),\n}\n' >> "$1"
}

# Every form, marked, alternating the two classes; one fragment-shaped
# arm (`<pattern> => return`) besides.
gate_plant_clean() {
  local t=$1 form n=0 file
  gate_plant_clean_sources "$t"
  mkdir -p "$t/crates/marked/src"
  file=$t/crates/marked/src/lib.rs
  gate_plant_mirror "$file"
  for form in "${GATE_PLANT_FORMS[@]}"; do
    if [ $((n % 2)) -eq 0 ]; then
      PLANT_MARKER="audited — the arm beside it reads the other variant"
    else
      PLANT_MARKER="unaudited — no arm that asks the same question of the same pair is named"
    fi
    gate_plant_site "$file" "marked_$n" "$form"
    n=$((n + 1))
  done
  PLANT_MARKER="audited — refused by name"
  gate_plant_site "$file" marked_fragment arm-fragment "crate::live::BoundaryMember::Isolated { .. } => return"
  PLANT_MARKER=
}

plant_unmarked_let() {
  mkdir -p "$1/crates/planted/src"
  gate_plant_site "$1/crates/planted/src/lib.rs" arrived_unmarked oneline
}

plant_unmarked_arm() {
  mkdir -p "$1/crates/planted/src"
  gate_plant_site "$1/crates/planted/src/lib.rs" arrived_unmarked_arm arm-named-underscore
}

# A discard on a mirror of the boundary, on a variant only the planted
# declaration names: red, so the mirror's variants are read, not spelled.
plant_unmarked_mirror() {
  mkdir -p "$1/crates/planted/src"
  gate_plant_mirror "$1/crates/planted/src/lib.rs"
  gate_plant_site "$1/crates/planted/src/lib.rs" arrived_on_a_mirror mirror-arm
}

# One discard in a file that spells one of the words the scan finds its
# files by, and no other. The mirror's declaration stands in another file.
plant_one_word() {
  mkdir -p "$2/crates/planted/src"
  gate_plant_mirror "$2/crates/planted/src/mirror.rs"
  printf 'fn alone() {\n    match x {\n        %s => continue,\n        other => use_it(other),\n    }\n}\n' "$1" \
    > "$2/crates/planted/src/lib.rs"
}

# An unmarked discard under one layer of wrapping (`Ok(…)`): red.
plant_unmarked_wrapped_arm() {
  mkdir -p "$1/crates/planted/src"
  gate_plant_mirror "$1/crates/planted/src/lib.rs"
  gate_plant_site "$1/crates/planted/src/lib.rs" arrived_wrapped wrapped-arm
}

# An unmarked enum of the same shape is no mirror: its discard passes.
plant_unmarked_lookalike() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub(crate) enum Lookalike {\n    Lone(VertexKey),\n    Torn(LoopKey),\n}\n'
    printf 'fn unmarked() {\n    match read {\n        Lookalike::Torn(_) => return,\n        other => use_it(other),\n    }\n}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# THE SAME DISCARD IN A FILE WHOSE PATH CARRIES A COLON, which is legal
# here and in git. The case is asserted on the PATH the UNMARKED line
# carries: read to the first colon, the reader named
# `crates/planted/src/a` — a path no reader can open — and gave that key
# to every other file whose path begins the same way.
plant_unmarked_colon_path() {
  mkdir -p "$1/crates/planted/src"
  gate_plant_site "$1/crates/planted/src/a:b.rs" arrived_in_a_colon_path oneline
}

# The same discard in a colon path, marked: the marker is found there too.
plant_marked_colon_path() {
  mkdir -p "$1/crates/planted/src"
  PLANT_MARKER="unaudited — open" gate_plant_site "$1/crates/planted/src/a:b.rs" marked_in_a_colon_path oneline
}

# A helper `fn` declared and closed inside the body that holds the
# discard: the nearest PRECEDING `fn` is the helper, the enclosing one
# is the outer body, and the diagnosis has to name the outer body.
plant_nested_helper_fn() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'fn outer_holder() {\n'
    printf '    fn inner_helper() -> bool {\n'
    printf '        true\n'
    printf '    }\n'
    printf '    for lk in loops {\n'
    printf '        let LoopBoundary::Cycle { first } = lp.boundary else { continue; };\n'
    printf '        use_it(first);\n'
    printf '    }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A discard in a `fn` whose signature holds an array type: the `;` of
# `[T; 2]` is inside the signature, so it must not drop the pending name
# and leave the site keyed to `(no enclosing fn)`.
plant_array_type_signature() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'fn arrayed_signature(ends: [VertexKey; 2]) -> [u8; 2] {\n'
    printf '    for lk in loops {\n'
    printf '        let LoopBoundary::Cycle { first } = lp.boundary else { continue; };\n'
    printf '        use_it(first);\n'
    printf '    }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

# A marker whose discard went away.
plant_stale() {
  mkdir -p "$1/crates/planted/src"
  printf 'fn gone() {\n    // loop-discard: audited — the discard went\n    let x = 1;\n}\n' > "$1/crates/planted/src/lib.rs"
}

# A marker of another class, and one with no reason.
plant_bad_class() {
  mkdir -p "$1/crates/planted/src"
  PLANT_MARKER="maybe-audited — not a class" gate_plant_site "$1/crates/planted/src/lib.rs" bad_class oneline
}

plant_no_reason() {
  mkdir -p "$1/crates/planted/src"
  PLANT_MARKER="audited" gate_plant_site "$1/crates/planted/src/lib.rs" no_reason oneline
}

# A second discard in the next statement under an audited one's marker:
# without a marker of its own it does not inherit the audit.
plant_second_under_one_marker() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'fn two() {\n'
    printf '    for lk in loops {\n'
    printf '        // loop-discard: audited — the first one only\n'
    printf '        let LoopBoundary::Cycle { first } = lp.boundary else { continue; };\n'
    printf '        let LoopBoundary::Empty { vertex } = lq.boundary else { continue; };\n'
    printf '        use_it(first, vertex);\n'
    printf '    }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

plant_other_enum_discard() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'fn other_enum() {\n'
    printf '    for lk in loops {\n'
    printf '        let CurveGeom::Certified { first } = c.geom else { continue; };\n'
    printf '        use_it(first);\n'
    printf '    }\n'
    printf '    match lp.kind {\n'
    printf '        EdgeKind::Empty { .. } => continue,\n'
    printf '        EdgeKind::Cycle { first } => use_it(first),\n'
    printf '    }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

plant_bound_and_used() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'fn bound_and_used() {\n'
    printf '    match loop_data.boundary {\n'
    printf '        LoopBoundary::Cycle { first } => first,\n'
    printf '        LoopBoundary::Empty { vertex: lone } if loop_key == outer => {\n'
    printf '            return Err(corrupt(lone));\n'
    printf '        }\n'
    printf '        LoopBoundary::Empty { vertex: lone } => {\n'
    printf '            extent = extent.max(dist(lone));\n'
    printf '            continue;\n'
    printf '        }\n'
    printf '    }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

plant_prose_and_predicate() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '//! Never write `let LoopBoundary::Cycle { first } = b else { continue };`\n'
    printf '/* nor LoopBoundary::Empty { .. } => continue, in a block comment */\n'
    printf 'const WHY: &str = "LoopBoundary::Empty { .. } => {}";\n'
    printf 'fn predicate() -> bool {\n'
    printf '    matches!(loop_data.boundary, LoopBoundary::Empty { .. })\n'
    printf '} // nor LoopBoundary::Cycle { .. } => return, in a trailing one\n'
  } > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="carries no marker"
  gate_selftest_clean
  # The reader is awk, so an awk that cannot run is this gate's silent
  # failure: it produces no records, and no records is what a tree with
  # no discards produces.
  gate_selftest_without_tool awk "could not build the code-only"
  gate_selftest_case "$want" plant_unmarked_let
  gate_selftest_case "$want" plant_unmarked_arm
  local pattern
  for pattern in 'Self::Cycle { .. }' 'Self::Empty { .. }' 'BoundaryMember::Edge { .. }' 'UncheckedLoop::Torn(_)'; do
    gate_selftest_case "UNMARKED crates/planted/src/lib.rs:3 in alone" plant_one_word "$pattern"
  done
  gate_selftest_case "UNMARKED crates/planted/src/lib.rs:" plant_unmarked_mirror
  gate_selftest_case "UNMARKED crates/planted/src/lib.rs:" plant_unmarked_wrapped_arm
  gate_selftest_case "in outer_holder" plant_nested_helper_fn
  gate_selftest_case "in arrayed_signature" plant_array_type_signature
  gate_selftest_case "UNMARKED crates/planted/src/a:b.rs:" plant_unmarked_colon_path
  gate_selftest_case "UNMARKED crates/planted/src/lib.rs:5 " plant_second_under_one_marker
  gate_selftest_case "covers no discard" plant_stale
  gate_selftest_case "is not a class" plant_bad_class
  gate_selftest_case "with no reason" plant_no_reason
  gate_selftest_passes "a marked discard in a file whose path carries a colon" plant_marked_colon_path
  gate_selftest_passes "a let-else and a match arm discarding some OTHER enum" plant_other_enum_discard
  gate_selftest_passes "a discard on an enum of the same shape that carries no mirror marker" plant_unmarked_lookalike
  gate_selftest_passes "a LoopBoundary value BOUND and used, not discarded" plant_bound_and_used
  gate_selftest_passes "the spelling in prose, in a doc comment, in a string literal and inside matches!" plant_prose_and_predicate
  printf '%s selftest OK: passes a tree whose every discard is marked, across every spelling the matchers accept (mirror variants included) and with every site under a comment-only line, which the shared reader must not make a record of; fires on an unmarked let-else, an unmarked match arm, a file whose one word of a boundary is Cycle, Empty, BoundaryMember or a mirror declared elsewhere, an unmarked discard on a variant only a marked mirror type declaration names, an unmarked arm under one layer of wrapping, an unmarked discard in a file whose PATH carries a colon — named whole in the line that reports it — a second discard in the statement under another one'"'"'s marker, a stale marker, a marker of no class and one with no reason; names the ENCLOSING fn rather than a closed helper; stays quiet on another enum, on an unmarked enum shaped like a mirror, on a bound-and-used value and on prose; and stays RED, with a diagnosis, when the reader itself cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
