#!/usr/bin/env bash
# lib.sh — shared plumbing for the discipline gates.
#
# THE INVARIANT: every gate in this directory has exactly ONE home.
# `scripts/run-gates.sh` runs every `*.sh` here except this file (plain
# in ci.yml's `lint` job, `--selftest` in nightly.yml's), so the roster
# is the directory and is written nowhere else.
#
# WHY `scripts/` AND NOT `local-scripts/`: every workflow job runs
# `rm -rf local-scripts` right after checkout, so hosted CI cannot read
# anything there. `scripts/ci-filter.py` classifies a change here as an
# aux path: the lint job, which runs this directory, runs on every tier.
#
# Each gate script takes `--root DIR` (the tree to scan; default is this
# repo) and `--selftest` (assert the gate passes a clean fixture and
# fires on a planted one, then exit).

# Repo root, derived from this file's location (scripts/gates/lib.sh).
GATE_REPO_ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
GATE_ROOT=$GATE_REPO_ROOT
# Where the Python gates import their shared lexer (`rust_strip.py`) from,
# whichever root they scan.
export GATE_LIB_DIR=$GATE_REPO_ROOT/scripts/gates
GATE_SELFTEST=false
GATE_SCAN_FILES=0
# Filled in by gate_require_crate_sources, so a gate reads the same file
# set it counted rather than re-deriving one. GATE_PRODUCTION_FILES is
# the same list less the test-only mounts, filled in by
# gate_production_sources — declared here rather than only there, so a
# guard may ask whether the narrowing ran without tripping `set -u`.
GATE_SOURCE_FILES=()
GATE_PRODUCTION_FILES=()
# Extra argv the self-test harness passes to each real invocation. A gate
# with more than one MODE needs it: the mode has to reach the subprocess
# through the command line, because setting a global here no longer
# reaches the gate — which is the point of running it as a subprocess.
GATE_SELFTEST_ARGS=()

# The marker `gate_grep` leaves behind when a matcher could not run.
# Named from `$$`, which is the GATE's pid inside a pipeline stage and
# inside a process substitution too — so every subshell of one run names
# the same file, and two gates running at once never share one.
GATE_MATCHER_FAILED=${TMPDIR:-/tmp}/gate-matcher-failed.$$
# A citation of a `work/` row, `work/<program>/<id>` with or without
# `.md`: the one spelling, read by `pin-cites-an-open-row.sh` (awk), by
# `work-bound-says-what-it-is.sh` and,
# through `engine-leaves.sh`, by `engine_leaves.py` (Python), so both
# take the same text for a citation. An ERE both dialects read alike.
GATE_ROW_CITATION_ERE='work/[a-z0-9-]+/[A-Za-z0-9_.-]*[A-Za-z0-9]'
# `gate_base_file`'s copy of a file at the base, named and removed
# the same way.
GATE_BASE_FILE=${TMPDIR:-/tmp}/gate-base.$$
# `gate_base_tree`'s copy of a compared commit's tree, named and removed
# the same way.
GATE_BASE_TREE=${TMPDIR:-/tmp}/gate-base-tree.$$
# Where a gate keeps a view too large to hold in a shell variable
# (`$GATE_VIEW_FILE.<name>`), named and removed the same way.
GATE_VIEW_FILE=${TMPDIR:-/tmp}/gate-view.$$

gate_parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --selftest) GATE_SELFTEST=true ;;
      --root) GATE_ROOT=$2; shift ;;
      *) printf 'usage: %s [--selftest] [--root DIR]\n' "$0" >&2; exit 2 ;;
    esac
    shift
  done
}

# One message text serves both halves: hosted CI wants the `::error::`
# annotation (it surfaces in the Actions UI against the failing step), a
# local run wants the plain form.
#
# STDERR, NOT STDOUT, and it is not a style choice. A gate whose stdout
# is consumed — `probe-suite-census.sh` emits a crate list and a suite
# list that CI reads — has one diagnosis path and one data path, and
# writing the diagnosis into the data corrupts the data. Worse, a
# `gate_error` inside a command substitution had its message CAPTURED
# and thrown away: the caller then died at the failed assignment with
# nothing on screen, which is S157 wearing different clothes.
gate_error() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    printf '::error::%s\n' "$*" >&2
  else
    printf 'ERROR: %s\n' "$*" >&2
  fi
}

gate_name() { basename "$0" .sh; }

# gate_reader_died_refusal WHO STATUS [TAIL] — ONE TEXT for a reader or
# a matcher that COULD NOT RUN, which is the failure this whole file is
# a reaction to: a dead reader delivers nothing, every matcher below it
# finds nothing in what is missing, and that is byte-for-byte what a
# clean tree looks like. WHO names the reader in the caller's own words
# (it is what a self-test aims at), TAIL is whatever that caller knows
# and this text cannot.
#
# ONE TEXT BECAUSE IT IS ONE FACT. It was four spellings — `gate_grep`'s,
# the shared Rust reader's, the record columns' and
# `viewer-vocab-declared-once.sh`'s `reader_failed` — each saying the
# same thing differently, so a reader of a CI log met the same event
# under four descriptions and none of them was the canonical one. What
# is NOT this class, and keeps its own text: a refusal about something
# the gate READ and could not place (`gate_refuse_declaration`,
# `bit-identity-debug-only.sh`'s lost bracket depth), and the four
# refusals about a SKIP or a LIST being wrong, which are decisions and
# not deaths.
#
# THE MARKER, ALWAYS. The status alone cannot leave a pipeline stage or
# a substitution, and `gate_ok` is the one place a gate says green.
gate_reader_died_refusal() {
  gate_error "$(gate_name): $1 exited $2, so what it did not read is unknown and every check below it decided less than the gate claims — that is not a clean scan.${3:+ $3}"
  : >> "$GATE_MATCHER_FAILED"
  exit "$2"
}

# --- A CITED `work/` ROW -----------------------------------------------
#
# A marker or a pin that names the row it waits on is honest only while
# that row is open, so whoever holds one asks here.

gate_require_rows() {
  local rows=(work/*/*.md)
  if [ ! -f "${rows[0]}" ]; then
    gate_error "$(gate_name): no work/<program>/<id>.md under $PWD, so no citation can be resolved — that is not a pass"
    exit 1
  fi
}

# `work/<program>/<file>.md<TAB>status<TAB>kind` for every row, `-` where
# the header carries none (plan.md, log.md, …). The header is the first
# dozen lines; nothing past it is read.
gate_row_index() {
  awk 'FNR == 1 { st[FILENAME] = "-"; kd[FILENAME] = "-" }
       FNR > 12 { nextfile }
       /^status:/ { st[FILENAME] = $2 }
       /^kind:/ { kd[FILENAME] = $2 }
       END { for (f in st) print f "\t" st[f] "\t" kd[f] }' work/*/*.md \
    || gate_reader_died_refusal "the work/ row index (awk)" "$?"
}

# gate_row_faults CLOSED — reads `FILE<TAB>LINE<TAB>work/<program>/<id>`
# with a fourth column, `strict` where the row must be an open item and
# not only unclosed, and prints one line for each citation of a row that
# is closed, moved or missing. CLOSED is what the caller's reader does
# about a closed one. A row that moved is told at its new path: the id is
# the file name, so the same id under another program is the row meant.
gate_row_faults() {
  local index
  # `|| return`: a caller runs this in a command substitution, where `set
  # -e` is off, and with no index every open row would read as missing.
  index=$(gate_row_index) || return
  CLOSED="$1" awk -F'\t' '
    NR == FNR { st[$1] = $2; kd[$1] = $3; n = split($1, p, "/"); id = p[n]; at[id] = at[id] (at[id] ? " " : "") $1; next }
    $0 == "" { next }
    {
      path = $3; sub(/\.md$/, "", path); row = path ".md"
      if (row in st) {
        if (st[row] == "closed") print $1 ":" $2 ": cites " $3 " — that row is closed; " ENVIRON["CLOSED"]
        else if ($4 == "strict" && (kd[row] == "program" || st[row] !~ /^(open|spec|dispatched|review)$/)) print $1 ":" $2 ": cites " $3 " — that is not an open item (kind " kd[row] ", status " st[row] "); a pin rises only for a site an open item (open, spec, dispatched or review) retires, so cite that item"
        next
      }
      n = split(row, p, "/"); id = p[n]; live = ""; dead = ""
      m = split(at[id], hits, " ")
      for (k = 1; k <= m; k++) { if (st[hits[k]] == "closed") dead = hits[k]; else live = hits[k] }
      if (live != "") print $1 ":" $2 ": cites " $3 " — that row moved to " live "; cite it there"
      else if (dead != "") print $1 ":" $2 ": cites " $3 " — that row moved to " dead ", where it is closed; " ENVIRON["CLOSED"]
      else print $1 ":" $2 ": cites " $3 " — that row does not exist under work/; point it at the open row that owns the fix, or file one"
    }' <(printf '%s\n' "$index") - \
    || gate_reader_died_refusal "the row resolver (awk)" "$?"
}

# A GATE THAT SCANNED NOTHING IS NOT A PASS. `crates/*/src` is a glob:
# with no match bash hands the literal to grep, grep finds nothing, and
# the gate reports green for the wrong reason — green because it looked
# at an empty tree, not because the tree is clean. `--root` makes that
# reachable, so the scan target is proven before every scan.
gate_require_crate_sources() {
  local dirs=(crates/*/src)
  if [ ! -d "${dirs[0]}" ]; then
    gate_error "$(gate_name): no crates/*/src under $PWD — the gate scanned nothing, which is not a pass"
    exit 1
  fi
  mapfile -t GATE_SOURCE_FILES < <(find crates/*/src -type f -name '*.rs' | sort)
  GATE_SCAN_FILES=${#GATE_SOURCE_FILES[@]}
  if [ "$GATE_SCAN_FILES" -eq 0 ]; then
    gate_error "$(gate_name): no .rs files under crates/*/src in $PWD — the gate scanned nothing, which is not a pass"
    exit 1
  fi
}

# Same rule for a gate whose subject is one named file. Without this a
# renamed subject makes the gate pass green forever (see
# bit-identity-debug-only.sh's header for the live instance).
gate_require_file() {
  if [ ! -f "$1" ]; then
    gate_error "$(gate_name): $1 does not exist under $PWD — the gate's subject is gone, so it cannot decide; move the gate with the file or retire it deliberately"
    exit 1
  fi
  GATE_SCAN_FILES=1
}

# gate_ladder_entry_points — the ladder's entry points, one per line:
# each `pub fn climb*` in `geom_core::ladder` (crates/geom-core/src/ladder.rs),
# the one home a gate reading climbs takes its list from, so a combinator
# added there joins every such gate by construction. Sets
# `GATE_LADDER_ENTRY_POINTS`; a home that is gone or names none is an
# error, not an empty list. Its blind spot: it reads `^pub fn climb[a-z_]*`
# lines only, so an entry point named otherwise (`read_identity`), one
# narrower than `pub` (`pub(crate) fn`), or one whose `pub fn` line an
# attribute or a line break splits from its name is missed.
gate_ladder_entry_points() {
  local home=crates/geom-core/src/ladder.rs
  if [ ! -f "$home" ]; then
    gate_error "$(gate_name): $home does not exist under $PWD — the ladder's entry points are gone, so no climb can be read"
    exit 1
  fi
  GATE_LADDER_ENTRY_POINTS=$(sed -n 's/^pub fn \(climb[a-z_]*\)[<(].*/\1/p' "$home" | sort -u)
  if [ -z "$GATE_LADDER_ENTRY_POINTS" ]; then
    gate_error "$(gate_name): $home declares no \`pub fn climb*\` — the ladder's entry points are gone, so no climb can be read"
    exit 1
  fi
}

# WHAT A RATCHET COMPARES WITH. `GATE_BASE` names the base, a commit or
# tree in the root's repository; ci.yml's `lint` job sets it to the change
# filter's base and fetches that commit, since its own checkout is one
# commit deep. Run locally with `GATE_BASE=$(git merge-base HEAD
# origin/main)`, not `origin/main`: once main lowers a count past the
# branch's, a tip of main reads as a rise the branch never made. Unset,
# nothing is compared and the gate's green line says so.
#
# A change that merges main into another branch has a base that lacks main's
# work. `GATE_MERGED_MAIN` then lists the commits of main it merges in, and
# `GATE_FORK` those where the base and they parted. `scripts/merged-main.sh`
# computes both, for ci.yml's filter and for a local run (`merged-main.sh
# BRANCH origin/main`, with `GATE_BASE=BRANCH`), and both are empty where the
# base is main's tip. `census_ratchet.py` states what a count is then held to.

# gate_base_require — `GATE_BASE` and each of `GATE_MERGED_MAIN` and
# `GATE_FORK` name a commit or tree in the root's repository, or the gate
# stops: an unread commit is not a pass. Status 1, and nothing compared,
# when `GATE_BASE` is unset.
gate_base_require() {
  [ -n "${GATE_BASE:-}" ] || return 1
  if ! git cat-file -e "$GATE_BASE^{tree}" 2>/dev/null; then
    gate_error "$(gate_name): the base GATE_BASE=$GATE_BASE is not a commit in the repository at $PWD, so nothing can be compared with it; fetch it (git fetch --depth=1 origin $GATE_BASE). An unread base is not a pass"
    exit 1
  fi
  local ref
  for ref in ${GATE_MERGED_MAIN:-} ${GATE_FORK:-}; do
    if ! git cat-file -e "$ref^{tree}" 2>/dev/null; then
      gate_error "$(gate_name): $ref, named by GATE_MERGED_MAIN or GATE_FORK, is not a commit in the repository at $PWD, so main's rises cannot be told from this change's; fetch it (git fetch --depth=1 origin $ref). That is not a pass"
      exit 1
    fi
  done
}

# gate_base_holder FILE — the first of the base and the main this change
# merges in that holds FILE (relative to the root); status 1 where none does.
gate_base_holder() {
  local ref
  for ref in "$GATE_BASE" ${GATE_MERGED_MAIN:-}; do
    if git cat-file -e "$ref:./$1" 2>/dev/null; then
      printf '%s\n' "$ref"
      return 0
    fi
  done
  return 1
}

# gate_base_file FILE — FILE as its `gate_base_holder` holds it, written
# to `$GATE_BASE_FILE`. Status 1 when `GATE_BASE` is unset; a file none
# holds stops the gate.
gate_base_file() {
  gate_base_require || return 1
  local ref
  if ! ref=$(gate_base_holder "$1") || ! git show "$ref:./$1" > "$GATE_BASE_FILE" 2>/dev/null; then
    gate_error "$(gate_name): $1 is neither at the base $GATE_BASE nor in any main this change merges in, so there is no pin to compare with; a gate that is new in this change has nothing to be held to, so land it before its first pin moves"
    exit 1
  fi
}

# gate_base_tree REF PATHSPEC... — REF's copy of the paths a census reads,
# extracted under `$GATE_BASE_TREE`, so a count that only falls is held
# against THE SAME COUNTER run on that tree rather than against a table
# every change must edit. Each PATHSPEC is a `:(glob)` pattern
# (`crates/*/src/**`); one whose leading directory REF does not hold is
# skipped, so a tree without `benches/` is no error. An extraction that
# fails stops the gate.
gate_base_tree() {
  local ref=$1 p lead specs=()
  shift
  for p in "$@"; do
    lead=${p%%[*?[]*}
    lead=${lead%/}
    if [ -z "$lead" ] || git cat-file -e "$ref:./$lead" 2>/dev/null; then
      specs+=(":(glob)$p")
    fi
  done
  rm -rf "$GATE_BASE_TREE"
  mkdir -p "$GATE_BASE_TREE"
  [ "${#specs[@]}" -gt 0 ] || return 0
  if ! git archive --format=tar "$ref" -- "${specs[@]}" | tar -x -C "$GATE_BASE_TREE"; then
    gate_error "$(gate_name): $ref's tree could not be extracted ($*), so nothing can be compared with it — an unread base is not a pass"
    exit 1
  fi
}

# gate_base_same REF PATHSPEC... — whether the working tree holds, under the
# paths a census reads, exactly what REF does: no tracked file differs and
# no file, ignored or not, is there that git does not track. Where git does
# not look, the answer is no: a file it is told to leave alone
# (assume-unchanged, skip-worktree), and a directory under a PATHSPEC's
# fixed part that is a repository of its own, which git names whole, as
# `crates/d/`, and no PATHSPEC matches. So it is where git cannot say.
gate_base_same() {
  local ref=$1 p top specs=() tops=() found
  shift
  for p in "$@"; do
    specs+=(":(glob)$p")
    top=${p%%[*?[]*}
    case "$top" in "$p") ;; */*) top=${top%/*} ;; *) top=. ;; esac
    tops+=(":(literal)$top")
  done
  git diff --quiet "$ref" -- "${specs[@]}" 2>/dev/null || return 1
  found=$(git ls-files --others -- "${specs[@]}" 2>/dev/null) || return 1
  [ -z "$found" ] || return 1
  found=$(git ls-files -v -- "${specs[@]}" 2>/dev/null) || return 1
  ! grep -q '^[[:lower:]S] ' <<<"$found" || return 1
  found=$(git ls-files --others -- "${tops[@]}" 2>/dev/null) || return 1
  ! grep -qE '/"?$' <<<"$found"
}

# gate_base_renames REF PATH... — `OLD NEW` for every file git's rename
# detection moved under PATH between REF and the working tree, so REF's
# count follows its file. Stops the gate if git cannot list them.
gate_base_renames() {
  local ref=$1 raw
  shift
  if ! raw=$(git diff -M --name-status "$ref" -- "$@" 2>/dev/null); then
    gate_error "$(gate_name): git could not list the renames since $ref, so a moved file's count could not be followed — that is not a pass"
    exit 1
  fi
  awk '$1 ~ /^R/ { print $2, $3 }' <<<"$raw"
}

# gate_ratchet NOW OUT FLAG COUNTS_AT ARG... — writes to OUT the RAISED and
# CITED lines of `census_ratchet.py`, which states the rule (FLAG is its own,
# or empty), for NOW's counts. `COUNTS_AT REF TO ARG...` is the caller's
# reading of one commit: it writes REF's counts to TO.counts and the renames
# since it to TO.renames. The base is read alone first, and the merged main
# and its fork only where something is above it. Sets `GATE_BASE_READ`, what
# the counts were held to, for the gate's green line.
GATE_BASE_READ=
gate_ratchet() {
  local now=$1 out=$2 flag=$3 at=$4 commit ref to
  local -a commits=("base $GATE_BASE") compared=()
  shift 4
  GATE_BASE_READ="the base $GATE_BASE's"
  while :; do
    for commit in "${commits[@]}"; do
      ref=${commit#* }
      to=$GATE_VIEW_FILE.ref${#compared[@]}
      "$at" "$ref" "$to" "$@"
      compared+=("${commit%% *}" "$to.counts" "$to.renames")
    done
    if ! python3 "$GATE_LIB_DIR/census_ratchet.py" ${flag:+"$flag"} "$now" "${compared[@]}" > "$out"; then
      gate_error "$(gate_name): census_ratchet.py failed (its own message is above, if it had one), so the counts were not compared with the base's — that is not a pass"
      exit 1
    fi
    if [ "${#compared[@]}" -gt 3 ] || [ -z "${GATE_MERGED_MAIN:-}" ] || ! grep -q '^RAISED ' "$out"; then
      return 0
    fi
    commits=()
    for ref in $GATE_MERGED_MAIN; do commits+=("main $ref"); done
    for ref in ${GATE_FORK:-}; do commits+=("fork $ref"); done
    GATE_BASE_READ="$GATE_BASE_READ and what main brought (${GATE_MERGED_MAIN% }, since ${GATE_FORK% })"
    printf '%s: a count is above the base, so each is held to %s\n' "$(gate_name)" "$GATE_BASE_READ" >&2
  done
}

# THE BASE'S CENSUS. A gate whose counts only fall defines
# `census_of_tree [--counts-only]`: run from a tree's root, it reads that
# tree and prints its counter's `COUNT KIND N PATH` lines (and, unless
# `--counts-only`, the rest of its report). The base's half runs in the
# background while the gate reads its own tree. Where the two trees are the
# same under what the census reads (`gate_base_same`), one run of the
# counter is both, and the base's half does not run.
#
# gate_base_census_start SPEC... — extracts the base's SPECs
# (`gate_base_tree`) and starts `census_of_tree --counts-only` there.
# Status 1 when `GATE_BASE` is unset.
GATE_BASE_CENSUS_PID=
GATE_BASE_CENSUS_SPECS=()
gate_base_census_start() {
  gate_base_require || return 1
  GATE_BASE_CENSUS_SPECS=("$@")
  gate_base_same "$GATE_BASE" "$@" || gate_base_census_run "$GATE_BASE"
}

gate_base_census_run() {
  gate_base_tree "$1" "${GATE_BASE_CENSUS_SPECS[@]}"
  ( cd "$GATE_BASE_TREE" && census_of_tree --counts-only ) > "$GATE_VIEW_FILE.census-base" &
  GATE_BASE_CENSUS_PID=$!
}

# gate_base_census_compare NOW OUT PATH... — `gate_ratchet` over the
# census: each compared commit's counts are its tree's, following git's
# renames under PATH. Not in a command substitution: the base's census is
# this shell's child.
gate_base_census_compare() {
  local now=$1 out=$2
  shift 2
  gate_ratchet "$now" "$out" "" gate_base_census_at "$now" "$@"
}

# One commit's half of it; the base's is already running, or is NOW itself.
gate_base_census_at() {
  local ref=$1 to=$2 now=$3 status=0
  shift 3
  if [ -z "$GATE_BASE_CENSUS_PID" ] && gate_base_same "$ref" "${GATE_BASE_CENSUS_SPECS[@]}"; then
    cp "$now" "$to.counts"
    gate_base_renames "$ref" "$@" > "$to.renames"
    return 0
  fi
  [ -n "$GATE_BASE_CENSUS_PID" ] || gate_base_census_run "$ref"
  wait "$GATE_BASE_CENSUS_PID" || status=$?
  GATE_BASE_CENSUS_PID=
  if [ "$status" -ne 0 ]; then
    gate_error "$(gate_name): the counter failed on $ref's tree (exit $status; its own message is above, if it had one) — the base was not read, which is not a pass"
    exit 1
  fi
  mv "$GATE_VIEW_FILE.census-base" "$to.counts"
  gate_base_renames "$ref" "$@" > "$to.renames"
}

# gate_base_pins_compare FILE READ OUT — `gate_ratchet` over a pin file the
# tree holds: `READ PATH` prints a copy of FILE as `COUNT KIND N NAME`
# lines, and each compared commit's pins are its own copy's (none where it
# holds no FILE). A pin is held by NAME, spaces and all, and follows no
# rename. Status 1 when `GATE_BASE` is unset.
gate_base_pins_compare() {
  gate_base_require || return 1
  if ! "$2" "$1" > "$GATE_VIEW_FILE.pins"; then
    gate_error "$(gate_name): the pins of $1 could not be read (above, if the reader said why) — that is not a pass"
    exit 1
  fi
  gate_ratchet "$GATE_VIEW_FILE.pins" "$3" --by-name gate_base_pins_at "$1" "$2"
}

# One commit's half of it.
gate_base_pins_at() {
  local ref=$1 to=$2 file=$3 read=$4
  : > "$to.counts"
  : > "$to.renames"
  git cat-file -e "$ref:./$file" 2>/dev/null || return 0
  if ! git show "$ref:./$file" > "$GATE_BASE_FILE" || ! "$read" "$GATE_BASE_FILE" > "$to.counts"; then
    gate_error "$(gate_name): the pins of $file at $ref could not be read (above, if the reader said why), so they were not compared — that is not a pass"
    exit 1
  fi
}

# A MATCHER THAT DID NOT RUN IS NOT A CLEAN SCAN — the rule above,
# applied to the scan instead of to the file set. That asymmetry was the
# hole: two guards proved the gate had files to read, and nothing proved
# the reading happened.
#
# `grep` already separates the two cases. Exit 1 is "I searched and
# nothing matched"; exit 2 is "I could not search" — a malformed
# pattern, an unreadable file, a missing `-f` list — and a shell that
# cannot find `grep` at all reports 127. Every gate here sets
# `pipefail`, so all of those reach the pipeline through the same
# channel, and the trailing `|| true` that an exclusion filter
# legitimately needs for exit 1 swallowed the rest along with it. The
# gate then printed `OK: … (337 source files scanned)` having matched
# nothing, and the reassuring count was REAL, because a different guard
# produced it.
#
# `pipefail` cannot draw the distinction either, which is why the fix is
# not "drop the `|| true` and let pipefail speak". It reports the
# RIGHTMOST non-zero stage; a matcher that died fed nothing downstream,
# so the exclusion filter exits 1 on empty input and 1 is what the
# pipeline reports — the exact status a clean scan produces.
#
# So the distinction is drawn per stage, here, and the `|| true` goes
# away with it: exit 1 becomes exit 0 (the scan ran, nothing survived),
# anything else is diagnosed and ends the gate. A scanning pipeline
# writes `gate_grep` everywhere it wrote `grep`.
#
# NOT FOR `grep -q` USED AS A PREDICATE. `gate_require_*`'s callers ask
# `if ! grep -qxF …` and mean exit 1 as the answer; folding it to 0 here
# would invert them. Those spellings fail RED on an unsearchable subject
# (a misdiagnosed red, not a green), so they are left alone.
gate_grep() {
  local status=0
  grep "$@" || status=$?
  # An `if`, not `[ … ] && return 0`: as a bare `&&` list a false test
  # is a failed statement, and errexit would leave this function by the
  # one path that skips the diagnosis below. That is the defect this
  # helper exists to close, re-minted inside it.
  if [ "$status" -le 1 ]; then
    return 0
  fi
  # The call is echoed so the diagnosis names the matcher that died, but
  # TRIMMED: a gate hands `grep` a few hundred file operands, and a
  # diagnosis that buries its own first line under them is the reason a
  # reader scrolls past it.
  local shown="$*"
  if [ "${#shown}" -gt 160 ]; then
    shown="${shown:0:160}... (arguments trimmed)"
  fi
  # THE EXIT STATUS ALONE IS NOT ENOUGH, and this file is where that is
  # already known: a stage inside `< <(…)` feeding `mapfile` or a `while
  # read` cannot fail its caller, because a process substitution's
  # status is not the reader's. The marker crosses the boundary the
  # status cannot, and `gate_ok` — the single place a gate says green —
  # refuses to print over it. Both of those are
  # `gate_reader_died_refusal`'s, which is the one text for a reader that
  # could not run; what only this caller knows is that exit 1 was already
  # handled above, so a status reaching here is not "no match".
  gate_reader_died_refusal grep "$status" \
    "Exit 1 is \"no match\" and this is not that — it is grep saying it could not search. Call: grep $shown"
}

# gate_files_spelling ERE FILE... — the FILEs whose raw text matches ERE, a
# word or an alternation of words, one per line: the files worth reading
# through a view for a matcher that needs one of those words. It loses no
# site, because a word is one token and nothing can sit inside a token: a
# word the code view holds stands whole in the file. (The view closes up
# `fo/**/o`, which `rustc` reads as two words.) That is an argument about
# words alone, so an ERE with a space, a bracket or a path in it is not one
# to narrow by.
#
# A word left out reads as clean, so each word is held to the matcher: for
# every word of its ERE (and for one, where words are read off the tree) a
# caller's self-test plants a site in a file that spells no other of them,
# and that file must red. A new word comes with its plant.
gate_files_spelling() {
  local ere=$1; shift
  gate_grep -lE -e "$ere" -- "$@"
}

# Subshells INHERIT this trap, so the marker may only be removed by the
# gate itself: a `gate_grep` exiting inside a pipeline stage would
# otherwise delete its own evidence on the way out.
gate_matcher_marker_cleanup() {
  if [ "${BASHPID:-$$}" = "$$" ]; then
    if [ -n "$GATE_BASE_CENSUS_PID" ]; then kill "$GATE_BASE_CENSUS_PID" 2>/dev/null || true; fi
    rm -rf "$GATE_MATCHER_FAILED" "$GATE_BASE_FILE" "$GATE_BASE_TREE" "$GATE_VIEW_FILE".*
  fi
  return 0
}
trap gate_matcher_marker_cleanup EXIT

# Gates say what they proved.
#
# GATE_SCAN_NOUN names what was counted. Most gates scan `crates/*/src`
# and inherit the default; a gate whose subject is something else sets
# it, so the count it prints says what it actually looked at.
: "${GATE_SCAN_NOUN:=source file}"
gate_ok() {
  # THE CHOKE POINT. Every gate in this directory ends here, so this is
  # the one line that has to hold for "a gate reports green only for
  # what it actually scanned" to be a property of the directory rather
  # than of each call site's luck.
  if [ -e "$GATE_MATCHER_FAILED" ]; then
    rm -f "$GATE_MATCHER_FAILED"
    gate_error "$(gate_name): a matcher failed to run during this pass (diagnosed above), so what it did not match is unknown — that is not a pass"
    exit 1
  fi
  local plural=s
  [ "$GATE_SCAN_FILES" = 1 ] && plural=
  printf '%s OK: %s (%s %s%s scanned)\n' \
    "$(gate_name)" "$1" "$GATE_SCAN_FILES" "$GATE_SCAN_NOUN" "$plural"
}


# --- THE TEST-ONLY `cfg` ATTRIBUTE ------------------------------------
#
# ONE SPELLING, read by the reader's `--skip-cfg-test` predicate and by
# the module resolver below it. Both ask the same question — is this
# item compiled ONLY under `cfg(test)` — and asking it in two dialects
# is how a gate comes to skip an item its neighbour scans.
#
# ONLY A TEST-ONLY ATTRIBUTE COUNTS: `test` alone or inside an `all(…)`.
# `not(test)` marks the most production code there is, and `any(test, …)`
# marks an item that also exists under the other condition — in this tree
# the topo crate has a `test_support_impl` module gated on
# `any(debug_assertions, test, feature = "test-support")`, which is every
# debug build. Dropping either would be blind in the one direction that
# matters; scanning an item that could have been skipped only cries wolf.
# The second pattern is a SUBTRACTION from the first, not an alternative
# reading of it: a caller matches the first and refuses the second.
#
# THEY REACH `awk` THROUGH `ENVIRON`, NEVER `-v`. A `-v` assignment is
# processed for escape sequences before it is a regex, so `\(` in one is
# an unknown escape the hosted runner's `awk` warns about and a value it
# may hand on changed; `ENVIRON` carries the bytes.
#
# ONE TEXT IS READ AS TWO EREs — `grep -E`'s and `awk`'s — so it may use
# only what both spell the same way. `[^]]` (a `]` first in a bracket
# expression is a literal) and `[[:space:]]` agree in GNU grep, gawk and
# mawk; a GNU-only escape such as `\s` or `\b` does not, and a
# perl-regexp spelling would not be an ERE at all. Anything added here is
# checked against both readers, not against the one at hand.
GATE_CFG_TEST_RE='#\[cfg\(([^]]*[(,][[:space:]]*)?test[,)]'
GATE_CFG_TEST_NOT_RE='#\[cfg\([^]]*(any|not)\('

# --- THE SHARED RUST READER -------------------------------------------
#
# WHY THIS IS HERE. Every grep gate in this directory carried its own
# copy of the same one-line comment strip -- `grep -vE
# ':[0-9]+:\s*(//|///|//!)'` -- and it is leading-`//` only, so it is
# wrong in BOTH directions:
#
#   * CRY WOLF. A trailing comment is not stripped, so a line of prose
#     naming the forbidden spelling fires the gate. That is not
#     hypothetical: an `interval-square-allowlist.sh` entry was
#     justified in writing partly by a false positive, and a false red
#     is a nudge toward the allowlist rather than the fix. (That entry
#     — `linalg/mat.rs` — has since been discharged by converting the
#     site, so the example no longer resolves in that file; the
#     mechanism it names is why this reader exists.)
#   * GO BLIND. A block comment is stripped on no line at all, so the
#     matcher reads commented-out prose as code -- and, in the other
#     direction, a violation written after `/* ... */` on one line is
#     read as a comment by nothing and as code by the matcher, while
#     prose inside a `/* ... */` block reds the gate forever.
#
# STRING LITERALS are the third direction and the one that decides the
# interface. A blanket strip that also removed literals would make a
# gate whose needle IS a string literal vacuous. S117 sorts the guards
# that read source text by which of `test_utils::source`'s three views
# their needle wants — `code_only`, `code_and_literals` (comments
# stripped, literals KEPT) and `comments_only` (the inverse view: the
# needle is prose) — and this reader builds TWO of them: the CODE-ONLY
# view by default, because that is what most gates converted to it need
# (their needles are bounds, calls and operators), and
# `code_and_literals` under `--keep-literals` for a needle that contains
# a literal. WHICH gates take which is DERIVED, not copied —
# `grep -l gate_rust_code scripts/gates/*.sh | grep -v /lib.sh`,
# and the exclusion is part of the derivation rather than a subtraction
# left to the reader: this file names the function because it DEFINES
# it. For the same reason the paragraph below gives.
#
# THAT POPULATION HAS ONE HOME, AND IT IS NOT THIS COMMENT.
# `crates/test-utils/tests/reader_census.rs` carries one ledger line
# per site in the tree that reads Rust source as text, naming the view
# each takes, and a second quantity beside it — the sites still reading
# through something other than a shared lexer. Both live there and
# nowhere else: a count copied into prose goes stale in the silent
# direction, because the population grows by a reader arriving.
#
# `--keep-literals` IS ONE VIEW OF THE THREE, NOT A FOURTH. A needle
# whose own text contains a literal — `#[cfg(feature = "probe")]`, say —
# is looking for `feature = ""` under the code-only view and matches
# every cfg gate in the tree, so that view is not merely unhelpful for
# it but wrong. WHICH gates take this view is derived the way the
# paragraph above derives the rest, and is not named here. What keeping
# literals costs is stated where the needle is, because it is a property
# of the needle: a literal SPELLING the needle is indistinguishable from
# the code, and only a raw literal can spell one whose own quotes are
# unescaped.
#
# `--keep-literals` WITH `--skip-cfg-test` IS NOT REFUSED AND MEANS
# SOMETHING PARTICULAR, so it is written down rather than left to be
# discovered. The test-skip predicate and its brace counting run over
# the RECORD, so with literals kept a string spelling `#[cfg(test)]`
# opens a skip and braces inside literals count toward closing it — a
# skip that starts and ends in the wrong places. No caller combines
# them today. A caller that wants both owes the skip a literal-blind
# view of the same line, which is a change to this function and not a
# flag on it.
#
# THE THIRD VIEW IS NOT BUILT HERE. `comments_only` — the needle is
# prose — is the inverse selection, and its one caller in this
# directory (the census's `^//!` disposition sentences) reads the raw
# file for it. Building it would mean emitting what this scanner
# discards, which is a second traversal of the same lexer states rather
# than a flag on this one; the row that wants it is the row that adds
# a second such caller.
#
# THREE RECORD SHAPES, one lexer, because two hand-rolled Rust readers
# under `scripts/gates/` is how the leading-`//` strip came to be
# copied into every grep gate in this directory:
#
#   (default)      one record per CODE line
#   --statements   one record per STATEMENT, cut at `{`, `}` and `;`,
#                  whitespace collapsed. `rustfmt` wraps a long bound
#                  list as `T: Real\n    + PartialOrd,`, so a matcher
#                  anchored on a LINE is blind to the form the formatter
#                  converges on (S158's ruling). `{}`/`;` is where a
#                  generic list and its `where` clause end, so the
#                  statement is the unit those matchers actually mean.
#   --window N     one record per CODE line, joined with the next N-1 of
#                  them, whitespace collapsed — for a needle that spans
#                  a construct rather than ending at a delimiter
#                  (e.g. `== 0.0 { 0.0 }` across a line break).
#
# A LINE THAT CARRIES NO CODE IS NOT A RECORD, in any of the three, and
# a line holding only a comment is such a line: what survives the strip
# is its own indentation. Emitted, it would start a window over the code
# BELOW it and report that site twice, once at a line that holds none of
# it — so a matcher counting sites counts one too many, one line early.
# A blank line and a comment-only line are the same line to every needle
# here, and the reader says so.
#
# All three emit `FILE:LINE:TEXT`, the shape `grep -rn` emits, so a
# gate's downstream pipeline (its allowlist filters, its message) is
# unchanged by the swap. LINE is the line the record's own first CODE
# sits on: a statement or a window opening under a comment is reported
# at the code, never at the comment above it, so a hit a gate prints
# names a line that holds what it matched.
#
# WHAT IT KNOWS. `//`, `/* */` INCLUDING NESTING TO ANY DEPTH AND ACROSS
# ANY NUMBER OF LINES (Rust allows nested block comments; the `*/` that
# BALANCES the opener closes here, as it does in rustc and in
# `test_utils::source`), `"..."`, `r#"..."#`, `b"..."`, and char
# literals as distinct from lifetimes.
#
# WHAT IT CANNOT DO, ONE BLIND SPOT AT A TIME, because a list of names
# is not a statement of what each one is blind to. It is a lexer, not a
# parser, and each of these is left rather than fixed:
#
#   * `macro_rules!` BODIES ARE ORDINARY CODE. A body is lexed and
#     emitted like any other text, so every matcher reads what a macro
#     is WRITTEN as and never what it EXPANDS to. Both directions are
#     live: a forbidden spelling assembled from token fragments is
#     invisible, and one written literally inside a body nothing
#     invokes reds a gate. ACCEPTED because the fix is expanding Rust,
#     which is a compiler and not a reader — and the one gate whose
#     subject this actually is has its own row
#     (`clippy-panic-gate-blind-in-macros`) rather than a flag here.
#
#   * `include!`d TEXT IS NOT FOLLOWED, and the reason is that this
#     reader's unit is a file path its CALLER hands it. An included
#     file inside the caller's scan set is read in its own right; one
#     outside it is read by nothing. ACCEPTED because which files are
#     the subject is the caller's decision — `gate_require_crate_sources`
#     is where that set is fixed and proved non-empty — and a reader
#     that followed `include!` would scan files its caller never
#     counted, so the count a gate prints would stop naming what it
#     read.
#
#   * AN UNTERMINATED `/*` SWALLOWS THE REST OF ITS FILE, silently and
#     in the blind direction: from the opener to EOF nothing is
#     emitted, so every matcher reads that file as empty while the
#     count the gate prints — a FILE count, not a record count — does
#     not move. ACCEPTED because `rustc` REFUSES such a file, so only
#     source that does not compile can carry one and a gate is a claim
#     about code that compiles. Worth writing down for its direction: a
#     reader that force-closed the comment at EOF would cry wolf
#     instead, and this one cannot.
#
#   * `#[cfg]` OTHER THAN THE `test` SKIP IS SCANNED AS LIVE CODE, and
#     that is the deliberate half: an item behind `feature = "x"` or
#     `target_os = "…"` compiles under some configuration, so reading
#     it is right and skipping it would be blind exactly where a gate
#     is load-bearing. Even the `test` skip is opt-in per caller
#     (`--skip-cfg-test`) and refuses `any(…)`/`not(…)` for the reason
#     the attribute's own block above gives. The residue is one-directional:
#     an item behind a cfg that is false everywhere is still scanned,
#     which cries wolf and cannot go blind.
#
# AND WHAT IS NOT THIS READER'S BLIND SPOT. A needle that cannot match
# a shape the view faithfully carries is the MATCHER's blind spot, not
# the lexer's: `v[i] * v[i]` reaches the code view exactly as written,
# and a square matcher that only pairs bare identifiers is where that
# gap is stated. Keeping the two apart is what stops a fix landing in
# the wrong file.
gate_rust_code() {
  local skip_cfg_test=0 mode=lines window=0 keep_literals=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --skip-cfg-test) skip_cfg_test=1; shift ;;
      --keep-literals) keep_literals=1; shift ;;
      --statements) mode=statements; shift ;;
      --window) mode=window; window=$2; shift 2 ;;
      *) break ;;
    esac
  done
  [ $# -gt 0 ] || return 0
  local key="c${skip_cfg_test}l${keep_literals}-$mode$window"
  gate_view_cache_serve "$key" "$@" && return 0
  gate_rust_read "$key" "" "$@"
}

# gate_rust_read KEYS DIR FILE... — the reader itself: one lexing of each
# FILE, and every view KEYS names built from it. A key is the one
# `gate_view_cache_key` files a view under (`c1l0-statements0`). With DIR
# empty KEYS is one key and its records go to stdout. Otherwise DIR is a
# view cache being built, and a file's records go to the entry its index
# names for it: `DIR/KEY/N`. The views share one stripped line and one
# window buffer, so keys that differ in keeping literals, and two windows,
# are refused.
gate_rust_read() {
  local status=0 keys=$1 dir=$2; shift 2
  GATE_CFG_TEST_RE="$GATE_CFG_TEST_RE" GATE_CFG_TEST_NOT_RE="$GATE_CFG_TEST_NOT_RE" \
  awk -v KEYS="$keys" -v DIR="$dir" '
    # A single quote cannot be written inside this program, which is
    # itself single-quoted; CODEBRK is built rather than spelled.
    BEGIN {
      Q = sprintf("%c", 39); CODEBRK = "[\"" Q "/]"
      views = split(KEYS, KEY, " ")
      for (v = 1; v <= views; v++) {
        if (!match(KEY[v], /^c[01]l[01]-(lines|statements|window)[0-9]+$/)) {
          print "ERROR: the shared Rust reader was asked for a view it does not build: " KEY[v] > "/dev/stderr"; failed = 1; exit 2
        }
        SKIPS[v] = substr(KEY[v], 2, 1) + 0; if (SKIPS[v]) SKIPTEST = 1
        KEEPLIT = substr(KEY[v], 4, 1) + 0
        if (KEEPLIT != substr(KEY[1], 4, 1) + 0) mixed = 1
        MODE[v] = substr(KEY[v], 6); match(MODE[v], /[0-9]+$/)
        if (MODE[v] ~ /^window/) { WIN = substr(MODE[v], RSTART) + 0; windows++ }
        MODE[v] = substr(MODE[v], 1, RSTART - 1)
        DEST[v] = "/dev/stdout"
      }
      if (mixed || windows > 1 || (DIR == "" && views != 1)) {
        print "ERROR: the shared Rust reader cannot build these views in one reading: " KEYS > "/dev/stderr"; failed = 1; exit 2
      }
      if (DIR != "")
        while ((getline entry < (DIR "/index")) > 0) { split(entry, column, "\t"); id[column[3]] = column[1] }
    }
    # A KEPT LITERAL\x27S BRACES ARE NOT CODE: a test that searches its own
    # source for `"\n}\n"` once closed its `#[cfg(test)]` module early in
    # the skip below, and the rest of the module read as production. Each
    # piece of a literal the view keeps goes through `lit`, which tallies
    # its braces (`lo`, `lc`) for the skip to take back out.
    function lit(t,   u) {
      u = t; lo += gsub(/\{/, "{", u)
      u = t; lc += gsub(/\}/, "}", u)
      return t
    }
    FNR == 1 {
      state = 0; cdepth = 0; depth = 0; skipping = 0; seen_open = 0
      if (DIR != "") enter()
    }
    {
      s = $0; out = ""; i = 1; n = length(s); lo = 0; lc = 0
      # THE FAST PATH, and it is worth its four lines: a line carrying no
      # quote, no apostrophe and no block-comment opener has nothing in
      # it but code and possibly a trailing `//`. That is most of the
      # tree, and taking it without entering the scan below is the
      # difference between ~14 s and ~4 s over crates/*/src.
      if (state == 0 && index(s, "\"") == 0 && index(s, Q) == 0 &&
          index(s, "/*") == 0) {
        cpos = index(s, "//")
        out = (cpos > 0) ? substr(s, 1, cpos - 1) : s
        i = n + 1
      }
      # CHUNK JUMPS, not a character loop. Only `"`, `\x27` and `/` can
      # start a comment or a literal, so the scan copies the run of
      # ordinary code between them in one step. A per-character loop over
      # crates/*/src measured 43 s; this measures ~4 s, and CI runs it
      # once per gate.
      # BOTH FIGURES ARE ONE UNDATED READING ON ONE BOX and nothing
      # re-takes either — no register carries the wall clock of a gate,
      # and a threshold here would be a timing assertion inside a
      # correctness gate, which is the shape this repo keeps out of its
      # gates. What the choice rests on is the ORDER OF MAGNITUDE (a
      # rewrite that gave back the decade would be visible in any local
      # run of the discipline row), not on either number staying true.
      while (i <= n) {
        rest = substr(s, i)
        if (state == 1) {                      # inside /* ... */, nested
          # NESTING, the way rustc reads it and the way
          # `test_utils::source` models it: a `/*` inside a block
          # comment opens another, and the comment ends at the `*/` that
          # balances them. The EARLIER of the two tokens decides, so
          # `/*/` opens (its `/*` starts before its `*/`) and `*/*`
          # closes. Reading the first `*/` as the end instead put the
          # rest of an outer comment back into the code view — text a
          # matcher then reads as live source.
          #
          # THE DEPTH IS A STATE, NOT A PER-LINE TALLY, and that is
          # where this was wrong once: an opener was counted only when
          # a closer sat on the SAME line, so `/* outer` / `/* inner` /
          # `*/` left depth at one and the next `*/` ended the outer
          # comment early — the multi-line inner comment being the
          # ordinary way one is written. `cdepth` spans lines because
          # every opener and every closer is counted as the scan
          # reaches it, wherever it sits.
          o = index(rest, "/*"); p = index(rest, "*/")
          if (o > 0 && (p == 0 || o < p)) { cdepth++; i += o + 1; continue }
          if (p == 0) { i = n + 1; continue }
          cdepth--
          if (cdepth <= 0) { cdepth = 0; state = 0 }
          i += p + 1
          continue
        }
        if (state == 2) {                      # inside "..." (or b"...")
          p = match(rest, /["\\]/)
          if (p == 0) { if (KEEPLIT == 1) out = out lit(rest); i = n + 1; continue }
          if (substr(rest, p, 1) == "\\") {
            if (KEEPLIT == 1) out = out lit(substr(rest, 1, p + 1))
            i += p + 1; continue
          }
          if (KEEPLIT == 1) out = out lit(substr(rest, 1, p - 1))
          out = out "\""; state = 0; i += p
          continue
        }
        if (state == 3) {                      # inside r#*"..."#*
          p = index(rest, "\"" rawhashes)
          if (p == 0) { if (KEEPLIT == 1) out = out lit(rest); i = n + 1; continue }
          if (KEEPLIT == 1) out = out lit(substr(rest, 1, p - 1))
          out = out "\"" rawhashes; state = 0; i += p + rawh
          continue
        }
        p = match(rest, CODEBRK)
        if (p == 0) { out = out rest; i = n + 1; continue }
        out = out substr(rest, 1, p - 1); i += p - 1
        c = substr(s, i, 1)
        if (c == "/") {
          two = substr(s, i, 2)
          if (two == "//") { i = n + 1; continue }
          if (two == "/*") { state = 1; cdepth = 1; i += 2; continue }
          out = out "/"; i++
          continue
        }
        if (c == "\"") {
          # RAW AND BYTE PREFIXES ARE READ BACKWARDS from the quote,
          # because the scan above jumps to the quote and never sees the
          # `r`/`br`/`#` that came before it. Getting this wrong makes a
          # `r#"..."#` containing a quote desynchronise the whole file.
          k = i - 1; rawh = 0
          while (k >= 1 && substr(s, k, 1) == "#") { rawh++; k-- }
          israw = 0
          if (k >= 1 && substr(s, k, 1) == "r") {
            pk = k - 1
            if (pk >= 1 && substr(s, pk, 1) == "b") pk--
            if (pk < 1 || substr(s, pk, 1) !~ /[A-Za-z0-9_]/) israw = 1
          }
          out = out "\""
          if (israw == 1) { rawhashes = substr(s, i - rawh, rawh); state = 3 }
          else { rawh = 0; state = 2 }
          i++
          continue
        }
        # A char literal, or a lifetime/label. A quote-delimited single
        # character (escaped or not) is a literal; a quote followed by an
        # identifier and NOT closed is a lifetime, and reading that as a
        # literal is what corrupts a naive stripper for the whole rest of
        # the file.
        if (substr(s, i + 1, 1) == "\\") {
          j = i + 3          # the backslash escapes exactly one char
          while (j <= n && substr(s, j, 1) != Q) j++
          if (KEEPLIT == 1) out = out lit(substr(s, i, j - i + 1))
          else out = out Q Q
          i = j + 1; continue
        }
        if (substr(s, i + 2, 1) == Q) {
          if (KEEPLIT == 1) out = out lit(substr(s, i, 3))
          else out = out Q Q
          i += 3; continue
        }
        out = out Q; i++
      }

      # A line whose code content is whitespace is not a record: the
      # indentation of a comment-only line is all that survives the
      # strip, and a record made of it starts a window one line above
      # the code that window carries. It holds no brace and no `;`, so it
      # moves no state below either.
      if (out ~ /^[ \t]*$/) next

      # `#[cfg(test)]` items, dropped as whole brace-balanced blocks when
      # the caller asks. WHICH attribute is test-only is `GATE_CFG_TEST_RE`
      # and its subtraction, one spelling for this predicate and for the
      # module resolver — see their block above for what each says.
      # BRACE COUNTING IS PAID FOR ONLY BY THE CALLER THAT ASKED. `gsub`
      # over every line of crates/*/src costs ~8 s on its own, so the
      # gates that do not skip test modules never run it.
      dropped = 0
      if (SKIPTEST == 1) {
        opens = 0; closes = 0
        if (index(out, "{") > 0) opens = gsub(/\{/, "{", out)
        if (index(out, "}") > 0) closes = gsub(/\}/, "}", out)
        opens -= lo; closes -= lc
        if (skipping == 0 && out ~ ENVIRON["GATE_CFG_TEST_RE"] &&
            out !~ ENVIRON["GATE_CFG_TEST_NOT_RE"]) {
          skipping = 1; seen_open = 0; skip_depth = depth
        }
        if (skipping == 1) {
          if (opens > 0) seen_open = 1
          depth += opens - closes
          if (seen_open == 1 && depth <= skip_depth) skipping = 0
          else if (seen_open == 0 && index(out, ";") > 0) skipping = 0
          dropped = 1
        } else depth += opens - closes
      }
      for (v = 1; v <= views; v++) {
        if (dropped && SKIPS[v]) continue
        if (MODE[v] == "lines") { print FILENAME ":" FNR ":" out > DEST[v]; continue }
        if (MODE[v] == "window") {
          # Buffered per file, flushed when the file changes: a window
          # starting at line i needs the lines after it.
          if (FILENAME != wfile) { flushwin(v); wfile = FILENAME; wn = 0 }
          wn++; WT[wn] = out; WL[wn] = FNR
          continue
        }
        # --- statements ---------------------------------------------
        # NO CONTIGUITY ASSUMPTION. An earlier version of this joined
        # records only while their line numbers ran consecutively, which a
        # blank line or a column-zero block comment silently broke — the
        # statement reset and the matcher went blind mid-`where` clause.
        # A statement ends at a delimiter and at nothing else.
        if (FILENAME != sfile[v]) { flushstmt(v); sfile[v] = FILENAME; stmt[v] = ""; sline[v] = 0 }
        code = out
        while (length(code) > 0) {
          if (match(code, /[{};]/)) {
            cut = RSTART
            if (stmt[v] == "") sline[v] = FNR
            stmt[v] = stmt[v] " " substr(code, 1, cut - 1)
            emitstmt(v)
            code = substr(code, cut + 1)
          } else {
            if (stmt[v] == "") sline[v] = FNR
            stmt[v] = stmt[v] " " code
            code = ""
          }
        }
      }
    }
    function emitstmt(v,   t) {
      t = stmt[v]; stmt[v] = ""
      gsub(/[ \t]+/, " ", t); sub(/^ /, "", t); sub(/ $/, "", t)
      if (t != "") print sfile[v] ":" sline[v] ": " t > DEST[v]
      sline[v] = 0
    }
    function flushstmt(v) { if (stmt[v] != "") emitstmt(v) }
    function flushwin(v,   i, j, w) {
      for (i = 1; i <= wn; i++) {
        w = WT[i]
        for (j = i + 1; j <= i + WIN - 1 && j <= wn; j++) w = w " " WT[j]
        gsub(/[ \t]+/, " ", w); sub(/^ /, "", w); sub(/ $/, "", w)
        if (w != "") print wfile ":" WL[i] ": " w > DEST[v]
      }
      wn = 0
    }
    function flush(   v) {
      for (v = 1; v <= views; v++) {
        if (MODE[v] == "statements") flushstmt(v)
        else if (MODE[v] == "window") flushwin(v)
      }
    }
    # The file before is whole: its open statements go to its own entries.
    function enter(   v) {
      flush()
      if (!(FILENAME in id)) {
        print "ERROR: the view cache being built has no entry for " FILENAME > "/dev/stderr"; failed = 1; exit 1
      }
      for (v = 1; v <= views; v++) {
        if (DEST[v] != "/dev/stdout") close(DEST[v])
        DEST[v] = DIR "/" KEY[v] "/" id[FILENAME]
      }
    }
    END { if (!failed) flush() }
  ' "$@" || status=$?
  # A READER THAT DIED IS NOT AN EMPTY FILE SET — `gate_grep`'s rule,
  # applied to the other half of the scan. Every gate that reads Rust
  # through this function pipes its output into a matcher, so an `awk`
  # that cannot open a file, or is not on PATH at all, delivers NO
  # RECORDS and every matcher downstream then finds nothing: the gate
  # reads a dead reader as a clean tree. The marker is what crosses the
  # process substitutions and command substitutions the status cannot,
  # and `gate_ok` refuses to print over it.
  #
  # WHAT THIS HOLDS IS A NON-ZERO STATUS, AND NOTHING MORE. An `awk`
  # that writes half the view and exits 0 is not seen here: the caller
  # gets a short view, its matchers find nothing in what is missing, and
  # the count the gate prints comes from a different guard, so the green
  # is exactly as reassuring as it was wrong. Nothing in this directory
  # cross-checks record count against file count, and that is the shape
  # of the guard that would.
  [ "$status" -eq 0 ] && return 0
  gate_reader_died_refusal "the shared Rust reader" "$status" \
    "The code view is short of the files the caller handed it."
}

# --- THE VIEW CACHE: ONE READ OF THE TREE PER RUN ----------------------
#
# `scripts/run-gates.sh` runs every gate in this directory, and most of
# them read the same files through the same few views. Each view is a
# pure function of one file's bytes and the reader's flags — every
# lexer, skip and statement state resets at a file's first line and is
# flushed when the next file starts — so the view of a file list is the
# concatenation of each file's own view, in the order asked. The cache
# holds exactly that: one entry per view and file, for every `.rs` file in
# the tree, written by the reader above, which lexes each file once and
# builds every view from that (`gate_rust_read`).
# `gate_rust_code` serves a call from it when, and only when, every file
# the call names is in it and unchanged; any other call reads the tree
# as it always did. The test-only mount set (`gate_test_only_mounts`) is
# held the same way, keyed by the exact file list it was asked about.
#
# `GATE_VIEW_CACHE` NAMES THE CACHE, and `run-gates.sh` sets it for a
# plain run only. Unset, nothing here runs. SET, IT IS A CLAIM, and a
# claim that does not hold is a refusal and never a quiet fallback: a
# directory that is gone or that its builder did not finish, or an entry
# missing from it, stops the gate through the marker, because a view
# served from it would be short by what is missing.
#
# WHAT DECIDES A HIT. The cache's root is the directory the gate is in
# (`--root` elsewhere — every self-test fixture — reads the tree
# directly). Each file's path is the string the caller passed, matched
# exactly, so `./crates/x.rs` beside an indexed `crates/x.rs` is a miss,
# not a guess. Each file's `stat` (device, inode, size, mtime and ctime
# to the nanosecond) is the one taken before it was read, so a file
# written after the build is a miss. A path carrying a tab or a newline is
# not indexed, since the index is one tab-separated line per file. The
# same file named twice in a row is a miss too: the reader carries a
# statement or window across that seam, and the concatenation would not.
#
# `view-cache-agrees.sh` is the evidence: plain, every cached view of
# the tree against the reader's own; under `--selftest`, the same over a
# fixture built to break the reader, and each refusal above.
GATE_VIEW_CACHE_VIEWS=(
  ''
  '--skip-cfg-test'
  '--statements'
  '--skip-cfg-test --statements'
)
GATE_VIEW_CACHE_STAT='%d:%i:%s:%.9Y:%.9Z\n'

# The key `gate_rust_code` files a view under, from the same flags.
gate_view_cache_key() {
  local skip=0 keep=0 mode=lines window=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --skip-cfg-test) skip=1; shift ;;
      --keep-literals) keep=1; shift ;;
      --statements) mode=statements; shift ;;
      --window) mode=window; window=$2; shift 2 ;;
      *) return 2 ;;
    esac
  done
  printf 'c%sl%s-%s%s\n' "$skip" "$keep" "$mode" "$window"
}

gate_view_cache_refusal() {
  gate_error "$(gate_name): GATE_VIEW_CACHE=$GATE_VIEW_CACHE $1, so the views it would serve are unknown — that is not a scan. Unset GATE_VIEW_CACHE to read the tree directly."
  : >> "$GATE_MATCHER_FAILED"
  exit 1
}

# Status 0 when the cache serves the gate's working directory, 1 when no
# cache is named or it was built for another root; a cache named but not
# complete is the refusal.
gate_view_cache_applies() {
  [ -n "${GATE_VIEW_CACHE:-}" ] || return 1
  if [ ! -f "$GATE_VIEW_CACHE/complete" ] || [ ! -f "$GATE_VIEW_CACHE/root" ]; then
    gate_view_cache_refusal "names no complete view cache (the directory is gone or its builder did not finish)"
  fi
  [ . -ef "$(cat "$GATE_VIEW_CACHE/root")" ]
}

# gate_view_cache_entries KEY FILE... — the cache entries holding each
# FILE's view under KEY, one per line in the order given; status 1, and
# nothing printed, when any FILE is not a hit.
gate_view_cache_entries() {
  local key=$1 sigs; shift
  case "$*" in *$'\n'*) return 1 ;; esac
  sigs=$(stat -L --printf "$GATE_VIEW_CACHE_STAT" -- "$@" 2>/dev/null) || return 1
  paste -d '\t' <(printf '%s\n' "$sigs") <(printf '%s\n' "$@") \
    | awk -F '\t' -v D="$GATE_VIEW_CACHE/$key" '
        FILENAME == ARGV[1] { id[$3] = $1; sig[$3] = $2; next }
        NF != 2 || !($2 in id) || sig[$2] != $1 || $2 == prev { bad = 1; exit }
        { out[++n] = D "/" id[$2]; prev = $2 }
        END {
          if (bad) exit 1
          for (i = 1; i <= n; i++) print out[i]
        }' "$GATE_VIEW_CACHE/index" -
}

# gate_view_cache_serve KEY FILE... — `gate_rust_code`'s view of FILE...
# from the cache, status 0; status 1, and nothing written, when the call
# is not one the cache answers.
gate_view_cache_serve() {
  local key=$1 entries status=0; shift
  gate_view_cache_applies || return 1
  case " $(cat "$GATE_VIEW_CACHE/complete") " in *" $key "*) ;; *) return 1 ;; esac
  entries=$(gate_view_cache_entries "$key" "$@") || return 1
  local -a list
  mapfile -t list <<<"$entries"
  cat -- "${list[@]}" || status=$?
  [ "$status" -eq 0 ] && return 0
  gate_view_cache_refusal "is missing an entry its index names (cat exited $status)"
}

# gate_view_cache_build DIR — run from the root the cache is for; fills
# DIR, which exists and is empty, and writes `complete` last.
# The files are shared out to one reader per CPU, each building every view
# of its share in one pass, beside the mount set.
gate_view_cache_build() {
  local dir=$1 flags key status=0 share cpus
  local -a paths=() pids=() parts=() keys=()
  unset GATE_VIEW_CACHE
  mapfile -t paths < <(find . \( -name '.?*' -o -name target \) -prune -o -type f -name '*.rs' \
      ! -path "*"$'\t'"*" ! -path "*"$'\n'"*" -print | sed 's#^\./##' | LC_ALL=C sort)
  pwd -P > "$dir/root"
  if [ "${#paths[@]}" -gt 0 ]; then
    paste -d '\t' <(seq "${#paths[@]}") \
      <(stat -L --printf "$GATE_VIEW_CACHE_STAT" -- "${paths[@]}") \
      <(printf '%s\n' "${paths[@]}") > "$dir/index" || return 1
  else
    : > "$dir/index"
  fi
  for flags in "${GATE_VIEW_CACHE_VIEWS[@]}"; do
    # shellcheck disable=SC2086
    key=$(gate_view_cache_key $flags)
    keys+=("$key")
    # Every entry exists before a record is written to one: a file with no
    # record has an empty view, which is not a missing one.
    mkdir "$dir/$key" || return 1
    [ "${#paths[@]}" -eq 0 ] || (cd "$dir/$key" && seq "${#paths[@]}" | xargs touch) || return 1
  done
  cpus=${GATE_JOBS:-$(nproc 2>/dev/null || echo 1)}
  if [ "${#paths[@]}" -gt 0 ]; then
    # Each file to the share with the least in it so far, by size.
    awk -F '\t' -v D="$dir" -v N="$cpus" '{
        split($2, sig, ":"); least = 1
        for (i = 2; i <= N; i++) if (load[i] + 0 < load[least] + 0) least = i
        load[least] += sig[3]; print $3 > (D "/share." least)
      }' "$dir/index" || return 1
  fi
  for share in "$dir"/share.*; do
    [ -e "$share" ] || continue
    ( gate_view_cache_read "$dir" "${keys[*]}" "$share" ) &
    pids+=("$!"); parts+=("the views of ${share##*/}")
  done
  ( gate_view_cache_mounts "$dir" ) &
  pids+=("$!"); parts+=("the mount set")
  local i
  for i in "${!pids[@]}"; do
    if ! wait "${pids[$i]}"; then
      printf 'view cache: building %s failed\n' "${parts[$i]}" >&2
      status=1
    fi
  done
  [ "$status" -eq 0 ] || return 1
  printf '%s\n' "${keys[*]} mounts" > "$dir/complete"
}

# Every view of the files SHARE lists, one entry per view and file.
gate_view_cache_read() {
  local dir=$1 keys=$2 share=$3
  local -a paths
  mapfile -t paths < "$share"
  local GATE_MATCHER_FAILED=$share.reader-failed
  gate_rust_read "$keys" "$dir" "${paths[@]}" || return 1
  [ ! -e "$GATE_MATCHER_FAILED" ]
}

# The test-only mount set of `crates/*/src`, the list
# `gate_require_crate_sources` reads, keyed by that list and its stats.
# The resolver runs in a subshell of its own, so a refusal inside it
# (which exits) ends that subshell and not the build: the set is then
# not cached, the resolver's own diagnosis goes to the run log, and each
# gate that asks resolves the set itself and refuses with its own name.
gate_view_cache_mounts() {
  local dir=$1
  local GATE_MATCHER_FAILED=$dir/mounts.resolver-failed
  local -a src=()
  [ -d crates ] || return 0
  mapfile -t src < <(find crates/*/src -type f -name '*.rs' 2>/dev/null | sort)
  [ "${#src[@]}" -gt 0 ] || return 0
  if ! (gate_test_only_mounts "${src[@]}") > "$dir/mounts.out" 2> "$dir/mounts.err" \
      || [ -e "$GATE_MATCHER_FAILED" ]; then
    rm -f "$dir/mounts.out" "$GATE_MATCHER_FAILED"
    printf 'view cache: the test-only mount set is not cached, so each gate resolves it itself; the resolver said:\n' >&2
    cat "$dir/mounts.err" >&2
    return 0
  fi
  gate_view_cache_mounts_key "${src[@]}" > "$dir/mounts.key"
}

gate_view_cache_mounts_key() {
  paste -d '\t' <(stat -L --printf "$GATE_VIEW_CACHE_STAT" -- "$@") <(printf '%s\n' "$@")
}

# --- AN EXACT-TEXT SKIP, ANCHORED AT ITS HOME -------------------------
#
# A gate that forbids a spelling sometimes has to exempt the one place
# the spelling is RATIFIED — the trait that DEFINES the rule, the sealed
# declaration a module header argues for. The exemption is one line of
# text at one path, and never a file entry: allowlisting the file
# un-guards every other line in it.
#
# THREE THINGS MAKE ONE MECHANISM:
#
#   * THE FILTER IS ANCHORED AT THE HOME. Unanchored, the ratified text
#     is exempt wherever in the tree it is written, so the same
#     declaration copied into another crate rides the ratification, and
#     a home file that MOVES carries the text to a path the skip still
#     matches — silently. Anchored, both are ordinary scan hits.
#   * THE SUBJECT IS PROVED, not discovered as a confusing red on the
#     file that defines the rule. An exact-text skip is brittle by
#     design (that is what makes it narrow), so a reformat, a rename or
#     a retirement stops it matching, and the tempting repairs — widen
#     the skip to a name, allowlist the file — are both the thing the
#     skip exists to refuse.
#   * THE PATTERN IS DERIVED FROM THE PLAIN TEXT, once, and that is
#     what leaves the caller ONE spelling of it. A skip spelled by hand
#     carries its text twice — the plain line the subject check reads
#     verbatim, and an escaped twin the filter matches — with the
#     escaping and the view's own rendering (a statement record is cut
#     at `{`, `}` and `;` and has its whitespace collapsed) transcribed
#     into the twin by eye, and nothing checking that the two agree.
#     Here there is no twin: the record shape comes from the READER and
#     the escaping from `gate_ere_escape`.
#
# A MISSING HOME IS A RED, NOT AN ABSTENTION — argued at
# `gate_home_gone_refusal`, which is the text both skip mechanisms
# refuse with. `gate_require_file` answers the same question the same
# way for a gate's SCAN subject, and an exemption is a decision read out
# of a file exactly as a scan is.
#
# WHAT IT COSTS THE CALLER is one line in its clean fixture: the tree a
# gate calls clean has to carry the skip's own home, the way
# `bounds-allowlist.sh`'s clean fixture carries its alias roster's own
# subject. That is a gain and not a tax — the skip is LIVE in every
# fixture, so an anchor that over-narrows reds the clean case rather
# than waiting for the one fixture written to notice.

# THE DECLARED SKIP, held in globals because a gate has exactly one and
# every part of the mechanism asks about the same one: the filter, the
# subject check and the four planted cases. The pattern builder and the
# record reader take their inputs as ARGUMENTS as well (`…_for`), so a
# case that has to ask about a skip the gate does not declare — the
# escaping and two-record cases below — asks without writing to these.
GATE_EXACT_SKIP_HOME=
GATE_EXACT_SKIP_TEXTS=()
GATE_EXACT_SKIP_VIEW=()
GATE_EXACT_SKIP_SUBJECT=
GATE_EXACT_SKIP_REPAIR=

# Every ERE metacharacter, escaped — and ONLY those. Escaping an
# ordinary character is undefined in a POSIX ERE, so the set is written
# out rather than reached with a blanket `s/[^A-Za-z0-9]/\\&/g`.
gate_ere_escape() {
  printf '%s' "$1" | sed 's/[][\\^$.|?*+(){}]/\\&/g'
}

# --- THE COLUMNS OF A RECORD ---------------------------------------------
#
# WHERE THE FILE COLUMN ENDS, for every reader in this directory. A
# record is `FILE:LINE:TEXT` and a `:` is LEGAL in a path, here and in
# git, so "everything before the first colon" is the FILE column only
# while no scanned path carries one. Every reader that split there read
# a record from `a:b.rs` wrong, and wrong in the blind direction: a
# union deduplicated on `$1 ":" $2` collapses every site in such a file
# onto one key and drops all but the first, and a `mod` declaration
# narrowed with `^[^:]*:[0-9]+:` matches nothing at all — so a
# `#[cfg(test)] mod x;` is never registered and the subtree it mounts
# is read as production by every gate that narrows.
#
# THE READING IS THE `:LINE:` THE READER ITSELF EMITTED. All three of
# `gate_rust_code`'s views write the line number between two colons
# after the path, so the FILE column ends at the record's FIRST
# `:digits:`. One constant, one arithmetic, three ways in: the two
# filters below for a pipeline, and `GATE_RECORD_AWK` for a reader that
# needs the columns inside an `awk` program — through `ENVIRON` and
# never `-v`, for the reason the test-only `cfg` block above gives.
#
# THE ONE SHAPE NO READER OF A `FILE:LINE:TEXT` RECORD CAN RESOLVE, and
# it is registered here rather than once per gate: a path that carries a
# `:LINE:` SHAPE OF ITS OWN — `foo:12:bar.rs` — makes TWO well-formed
# readings of one record, and nothing in the record says which was
# meant. This reading takes the first `:digits:`, which is the SHORTER
# path. What that costs is per gate and stated where it bites —
# `bounds-allowlist.sh`'s KNOWN GAP 8 is the worked instance, where the
# site is placed in the shorter path's file rather than the file that
# gained the bound and a tail of the path reaches the bound walk as code. Population is
# zero (`find crates/*/src -name '*:*'` returns nothing) and narrower
# than the plain colon path, which every reader below takes exactly.
# Closing it means a reader that knows the scan's own file list instead
# of parsing the record — a different instrument, and one no gate here
# has.
GATE_RECORD_LINE_RE=':[0-9]+:'

# THE SAME READING INSIDE `awk`, and there is ONE way to reach it:
# `gate_record_awk [-v NAME=VALUE ...] PROGRAM [FILE ...]`, which puts
# the constant in the environment and prepends the snippet, so a caller
# writes its program and nothing else. Inside, call
# `gate_record_split($0)`: it answers 0 for a line carrying no `:LINE:`
# at all, and otherwise fills GR_FILE, GR_LINE and GR_TEXT. A FUNCTION
# rather than three `substr` calls per caller, because the offsets ARE
# the reading and a caller that respells them is a caller that can
# respell them wrong — which is how this directory came to hold seven
# hand-written `index($0, ":")` pairs, in six gates, each of them the
# first-colon split under another spelling.
#
# THE WRAPPER IS THE POINT, NOT A CONVENIENCE. Spelled by hand the call
# is two parts that must agree — the env assignment and the prepended
# snippet — at eleven sites, and the failure of forgetting the env half
# is SILENT in the worst way: `ENVIRON["GATE_RECORD_LINE_RE"]` is the
# empty string, `match(rec, "")` succeeds at position 1 with length 0,
# and every record reads as an empty FILE column and a whole-record
# TEXT. One call cannot half-arrive; and the function refuses the empty
# constant anyway (below), so the two-part spelling is unreachable and
# diagnosed rather than merely discouraged.
GATE_RECORD_AWK='
function gate_record_split(rec) {
  if (GR_LN == "") {
    GR_LN = ENVIRON["GATE_RECORD_LINE_RE"]
    # AN EMPTY CONSTANT IS NOT A READING. It matches at position 1 with
    # length 0, which would hand every caller an empty FILE column and
    # call it a record. The marker is what crosses a pipeline stage a
    # status cannot leave; gate_ok refuses to print over it.
    if (GR_LN == "") {
      print "ERROR: gate_record_split was reached with GATE_RECORD_LINE_RE unset, so where the FILE column ends was not decided and every column it handed back would be empty - call gate_record_awk rather than spelling the env and the snippet by hand" > "/dev/stderr"
      if (ENVIRON["GATE_MATCHER_FAILED"] != "") print "" >> ENVIRON["GATE_MATCHER_FAILED"]
      exit 2
    }
  }
  if (!match(rec, GR_LN)) { GR_FILE = ""; GR_LINE = ""; GR_TEXT = ""; return 0 }
  GR_FILE = substr(rec, 1, RSTART - 1)
  GR_LINE = substr(rec, RSTART + 1, RLENGTH - 2)
  GR_TEXT = substr(rec, RSTART + RLENGTH)
  return 1
}
'

# gate_record_awk — the one way in. `-v` assignments pass through in
# either spelling `awk` accepts; everything after the first non-option
# word is the program and its file operands. `GATE_MATCHER_FAILED` goes
# into the environment too, because the refusal above writes it from
# inside `awk`.
gate_record_awk() {
  local -a opts=()
  while [ $# -gt 0 ]; do
    case "$1" in
      -v) opts+=("$1" "$2"); shift 2 ;;
      -v*) opts+=("$1"); shift ;;
      *) break ;;
    esac
  done
  local prog=${1:-}
  [ $# -gt 0 ] && shift
  GATE_RECORD_LINE_RE="$GATE_RECORD_LINE_RE" \
  GATE_MATCHER_FAILED="$GATE_MATCHER_FAILED" \
    awk ${opts[@]+"${opts[@]}"} "$GATE_RECORD_AWK$prog" "$@"
}

# gate_record_file / gate_record_text — records on stdin, one column per
# line. A line carrying no `:LINE:` is not a record and passes through
# WHOLE rather than as an empty line: a reader that emptied it would
# hand its caller a list that is short by something it cannot see, which
# is the direction this file refuses everywhere else.
#
# A READER THAT DIED IS NOT AN EMPTY COLUMN, which is `gate_rust_code`'s
# rule at the other end of the same pipeline: these run as a pipeline
# stage, often inside a substitution whose status the caller never sees,
# so a dead `awk` would deliver no columns and every matcher downstream
# would find nothing in what is missing. The marker crosses what the
# status cannot and `gate_ok` refuses to print over it.
gate_record_column() {
  local status=0
  gate_record_awk -v COL="$1" '
    {
      if (!gate_record_split($0)) { print $0; next }
      print (COL == "file") ? GR_FILE : GR_TEXT
    }' || status=$?
  [ "$status" -eq 0 ] && return 0
  gate_reader_died_refusal "reading the $1 column of every record" "$status" \
    "The column list is short of the records the caller handed it."
}
gate_record_file() { gate_record_column file; }
gate_record_text() { gate_record_column text; }

# THE `FILE:LINE:` PREFIX EVERY RECORD CARRIES, in the two shapes a
# matcher wants it: pinned to one path, and open. All three of
# `gate_rust_code`'s views emit `FILE:LINE:TEXT`, so a matcher that
# reads records says where it is anchored here rather than respelling
# the shape.
#
# WHAT EACH OF THE THREE PARTS RULES OUT. This is the one place that
# argument is written; the callers and their fixtures point here.
#
# A home's only metacharacter is the extension's `.`, which unescaped
# reads as ANY character, and every scan set in this directory is
# `find -name '*.rs'`. Those two together rule out the flat `realXrs` a
# raw `real.rs` would also match — no scan returns it, so a fixture
# planted there proves the glob and not the anchor. What they do NOT
# rule out is a path that ends in `.rs` and carries a `:` OF ITS OWN,
# because a record is `FILE:LINE:TEXT` and a `:` in the pattern will
# land on that one. Three reachable shapes remain, one per part:
#
#   * unescaped path — `…/real_rs:9:x.rs`, whose `_` sits where the
#     wildcard is and whose `:9:` satisfies the rest of the anchor;
#   * no `[0-9]+` — `…/real.rs:x.rs`, the home followed by a colon that
#     is not a line number;
#   * no `^` — any path ENDING in the home, such as a vendored sub-tree
#     that repeats the crate layout.
#
# Narrow, not empty: a `:` is legal in a path here and in git.
#
# The escaping is one rule over path and text alike — the TEXT half is
# where it bites, since a ratified line carries `+`, `.` and brackets —
# and a reader should not have to case-split it to know the anchor is
# the path.
# IT IS AN ANCHOR AND IT IS NOT A PARSER — the distinction §"THE
# RECORD'S COLUMNS" above exists to hold. `^[^:]*` says "a FILE column
# with no colon of its own in it", which as an ANCHOR is exact and is
# the direction a skip wants: a record from a colon-carrying path is
# not CLAIMED by the open form, and the pinned form built below claims
# a colon-carrying home because the path goes in escaped. Asked instead
# where the FILE column ENDS, the same expression matches NOWHERE in a
# record from such a path, and every reader that took no match for "no
# such record" went blind on all of them. That question is
# `gate_record_split`'s, never this constant's.
#
# THE OPEN FORM HAS NO CALLER TODAY, said rather than left to be
# discovered: every anchor this directory builds is PINNED to a home, so
# what the constant carries is the shape and the argument above it, and
# the next matcher that wants "a record from any file" takes it from
# here instead of respelling it. A caller that reaches for it to find
# where a column ENDS has misread the paragraph above.
GATE_RECORD_PREFIX_RE="^[^:]*$GATE_RECORD_LINE_RE"
gate_record_anchor() {
  printf '^%s%s' "$(gate_ere_escape "$1")" "$GATE_RECORD_LINE_RE"
}

# LIST MEMBERSHIP, IN BASH: whether `$1` is one of the rest. Not
# `printf … | grep -qxF`, for two reasons. A grep that cannot run
# (exit 2) reads as "not in the list". And under `pipefail` the pipe
# races: bash's builtin `printf` writes once per line, `grep -q` exits
# at its first match, and the next write takes SIGPIPE, so a member
# near the front of a multi-line list reads as absent now and then.
gate_contains() {
  local needle=$1 item
  shift
  for item in "$@"; do
    [ "$item" = "$needle" ] && return 0
  done
  return 1
}

# THE ALTERNATION, which is the line every multi-part matcher in this
# file used to end on for itself. Held here so a builder says WHICH
# alternatives it is offering and nothing else, and so `|` is written
# once: an alternation assembled by hand is where a stray `|` at either
# end turns a filter into `grep -vE` over an empty alternative, which
# matches every record.
gate_ere_alternation() {
  local IFS='|'
  printf '%s' "$*"
}

# --- A REFUSAL A SUBSTITUTION WOULD SWALLOW ---------------------------
#
# THE ONE HOME OF THIS ARGUMENT; the sites that depend on it point here.
# A pattern builder is read as `gate_grep -vE "$(builder …)"`, so a
# refusal's `exit` inside it is the SUBSTITUTION's status and the
# expansion discards it: the gate prints its diagnosis on stderr, then
# filters on the empty pattern the refusal left behind — `grep -vE ''`
# drops EVERY record — matches nothing, and says `OK` with status 0. A
# diagnosis nothing acts on is not a refusal.
#
# TWO ROUTES MAKE ONE BITE, and a caller takes whichever its shape
# allows:
#
#   * CAPTURE IT IN A STATEMENT OF ITS OWN — `pat=$(builder …)` — so the
#     failure is the assignment's and errexit carries it out; or
#   * WRITE THE MARKER, `: >> "$GATE_MATCHER_FAILED"`, which crosses the
#     boundary a status cannot: `gate_ok` is the one place a gate says
#     green and it refuses to print over the marker.
#
# The two shared refusals below write the marker, so every caller of
# either has the second route whatever its shape.

# gate_no_homes_refusal WHO — ONE TEXT for the two guards over one home
# list: the builder's, which cannot be reached any other way, and
# `gate_require_homes`'s, which reads the same list one statement
# earlier. Two guards because they protect different callers; one text
# because a reader meeting the second should not have to decide whether
# it means something the first did not.
gate_no_homes_refusal() {
  gate_error "$(gate_name): $1 was given no home, and an empty alternation is not an empty skip — it matches every record, so the filter built from this list would drop the whole scan and the gate would go green over nothing"
  : >> "$GATE_MATCHER_FAILED"
  exit 1
}

# gate_home_gone_refusal HOME [TAIL] — ONE TEXT for the missing-home
# refusal of BOTH skip mechanisms, the anchored exact-text skip's and
# the whole-file skip's. TAIL is the caller's own closing sentence: the
# exact-text skip's declared repair, the whole-file skip's subject.
#
# WHY IT IS A RED AND NOT AN ABSTENTION, said once, here. A skip whose
# home is gone exempts nothing, and left standing it is a ratification
# the next file written at that path inherits without argument — D103's
# class, which this directory reds on twice over: `viewer-module-kinds.sh`
# on an exception whose site count has nothing behind it,
# `bounds-allowlist.sh` on a roster entry whose file is not in the tree.
gate_home_gone_refusal() {
  gate_error "$(gate_name): this gate's skip is anchored at a path this tree does not have — $1 is not a file under $PWD. A skip whose home is gone exempts nothing, and left standing it is a ratification the next file written at that path inherits without argument, so it is a red here and not an abstention. If the home MOVED, re-anchor the skip to the new path — what is at the new path is an ordinary hit and needs its own ratification; if what it exempted was RETIRED, drop it in the change that retires it.${2:+ $2}"
  : >> "$GATE_MATCHER_FAILED"
  exit 1
}

# gate_record_anchor_any HOME... — one built anchor per home, alternated.
# A gate that exempts several whole files reads this instead of joining
# `gate_record_anchor` itself; what each part of an anchor rules out is
# argued once, above, and not re-argued per caller.
#
# NO HOMES IS A REFUSAL, not an empty pattern, and it is terminal only
# through the marker: every caller reads this builder inside a
# substitution (§"A refusal a substitution would swallow").
gate_record_anchor_any() {
  [ $# -gt 0 ] || gate_no_homes_refusal gate_record_anchor_any
  local home
  local -a alts=()
  for home in "$@"; do
    alts+=("$(gate_record_anchor "$home")")
  done
  gate_ere_alternation "${alts[@]}"
}

# gate_require_homes SUBJECT HOME... — THE WHOLE-FILE SKIP'S SUBJECT
# CHECK, over exactly the list the filter is built from: every home is a
# file, and a file this gate's scan actually reads, or the gate reds.
# Why a missing home is a red and not an abstention is at
# `gate_home_gone_refusal` above; SUBJECT is what the skip would have
# exempted, in the caller's own words, which is the half a path alone
# cannot say — `gate_exact_skip`'s reason for demanding `--subject`,
# read for a skip whose unit is a whole file.
#
# A CALL OF ITS OWN, NOT A CHECK INSIDE `gate_record_anchor_any`, though
# that builder's every caller wants exactly this over exactly that
# argument: a refusal in the builder is a refusal inside a substitution
# (§"A refusal a substitution would swallow"), and this one is meant to
# read as an ordinary guard rather than as a marker write.
#
# CALLED AFTER THE FILE SET IS DECIDED AND BEFORE THE SCAN — after
# `gate_require_crate_sources`, or after `gate_production_sources` in a
# gate that narrows — because it READS that set. A tree with nothing to
# scan has no exemption to answer for either, and the guard that decided
# the set names the larger failure.
#
# ON DISK IS NOT ENOUGH, and that is the second half of the check: a
# home the scan never reads exempts nothing exactly as a missing one
# does. Three shapes reach it — a home outside `crates/*/src`, a home a
# `#[cfg(test)] mod` declaration mounts out of the production set, and a
# SYMLINK, which `[ -f ]` follows and `find -type f` does not, so it is
# in the tree and not in the scan. Membership answers all three, and the
# `[ -f ]` runs first only so a home that is simply gone gets the
# diagnosis about being gone.
gate_require_homes() {
  local subject=$1
  shift
  [ $# -gt 0 ] || gate_no_homes_refusal gate_require_homes
  # THE SET THE GATE JUST DECIDED: the production narrowing when it ran,
  # the full source list otherwise. `gate_production_sources` refuses on
  # an empty result, so a non-empty array is exactly "it ran".
  local -a scan=()
  if [ "${#GATE_PRODUCTION_FILES[@]}" -gt 0 ]; then
    scan=("${GATE_PRODUCTION_FILES[@]}")
  else
    scan=("${GATE_SOURCE_FILES[@]}")
  fi
  local home f scanned
  for home in "$@"; do
    [ -f "$home" ] || gate_home_gone_refusal "$home" \
      "The skip anchored there would have exempted $subject."
    scanned=false
    for f in ${scan[@]+"${scan[@]}"}; do
      if [ "$f" = "$home" ]; then scanned=true; break; fi
    done
    if [ "$scanned" = false ]; then
      gate_error "$(gate_name): $home is in this tree but is not one of the $GATE_SCAN_FILES file(s) this gate scans, and the gate's whole-file skip is anchored at it — a home the scan never reads exempts nothing, exactly as a missing one does. The skip anchored there would have exempted $subject. Re-anchor the skip at a file the gate actually reads, or drop it in the change that moved the home out of the scan"
      : >> "$GATE_MATCHER_FAILED"
      exit 1
    fi
  done
}

# gate_exact_skip [READER FLAGS] --subject S --repair R HOME TEXT... —
# declare the gate's one anchored exact-text skip. READER FLAGS are
# `gate_rust_code`'s, and they must be the ones the gate reads its scan
# through: the record a text renders as is a property of the view.
# S and R are the two halves of the subject check's diagnosis — S names
# what is skipped and carries its own verb ("the … lines this gate skips
# by exact text are"), R says which repair is meant, because the two
# repairs a reader reaches for first are the ones the skip refuses.
#
# IT RECORDS AND COMPUTES NOTHING. Gates call this at the top level, so
# it runs before `gate_main` has proved TMPDIR writable or entered
# `--root`; a helper that read a file or forked here would fail those
# cases at the wrong line and with the wrong diagnosis.
gate_exact_skip() {
  GATE_EXACT_SKIP_VIEW=()
  GATE_EXACT_SKIP_SUBJECT=
  GATE_EXACT_SKIP_REPAIR=
  while [ $# -gt 0 ]; do
    case "$1" in
      --subject) GATE_EXACT_SKIP_SUBJECT=$2; shift 2 ;;
      --repair) GATE_EXACT_SKIP_REPAIR=$2; shift 2 ;;
      --window) GATE_EXACT_SKIP_VIEW+=("$1" "$2"); shift 2 ;;
      --statements|--keep-literals|--skip-cfg-test)
        GATE_EXACT_SKIP_VIEW+=("$1"); shift ;;
      *) break ;;
    esac
  done
  GATE_EXACT_SKIP_HOME=${1:-}
  [ $# -gt 1 ] || {
    gate_error "$(gate_name): gate_exact_skip needs a HOME and at least one TEXT"
    exit 1
  }
  shift
  GATE_EXACT_SKIP_TEXTS=("$@")
  [ -n "$GATE_EXACT_SKIP_SUBJECT" ] && [ -n "$GATE_EXACT_SKIP_REPAIR" ] || {
    gate_error "$(gate_name): gate_exact_skip needs --subject and --repair — the subject check's diagnosis is the whole reason the skip is allowed to be brittle"
    exit 1
  }
}

# gate_exact_skip_record_for VIEW TEXT — THE RECORD ONE TEXT RENDERS AS,
# read out of the reader itself rather than transcribed. The text is
# handed to `gate_rust_code` as a file of its own, so what comes back is
# exactly what the scan would carry for that line, whitespace collapsing
# and delimiter cutting included, and the `FILE:LINE:` prefix is dropped
# — by `gate_record_text`, the one reading of that column — because the
# anchor supplies it. VIEW is the reader's flags as one word-split
# string, empty for the line view. The text is handed over as a process
# substitution, whose `/dev/fd/N` path carries no colon, so this caller
# could not tell the two readings apart; it takes the shared one because
# the expression is the same expression, and a site left behind is the
# one a later reader copies.
#
# EXACTLY ONE RECORD, or the skip is refused, and the refusal ENDS the
# gate. A text that renders as two records (a `;` or a `{` in the middle
# of it, under the statement view) or as none (a text the view discards,
# a comment among them) builds a pattern that matches something other
# than the line it names, and a skip that drops the wrong thing — or
# nothing — is indistinguishable from one that works until the day it is
# needed. The refusal is terminal by the shape of its CALLER, which is
# why the builder below captures this in a statement of its own.
gate_exact_skip_record_for() {
  local view=$1
  local -a recs=()
  # UNQUOTED ON PURPOSE: VIEW is a flag list, and its words are the
  # reader's arguments.
  # shellcheck disable=SC2086
  mapfile -t recs < <(gate_rust_code $view <(printf '%s\n' "$2") \
    | gate_record_text)
  if [ "${#recs[@]}" -ne 1 ]; then
    gate_error "$(gate_name): the skipped text \`$2\` renders as ${#recs[@]} records in this gate's view, and a skip is one record — so the pattern built from it would match something other than the line it names. Re-derive the skip against a single record of the view the gate reads"
    : >> "$GATE_MATCHER_FAILED"
    exit 1
  fi
  printf '%s' "${recs[0]}"
}

# gate_exact_skip_pattern_for VIEW HOME TEXT... — the filter's pattern:
# one anchored alternative per text, anchored at BOTH ends so alternation
# cannot widen one.
#
# THE RECORD IS CAPTURED IN A STATEMENT OF ITS OWN — the first route in
# §"A refusal a substitution would swallow" — and NESTING is the shape
# that makes it necessary here. Written as `$(gate_ere_escape
# "$(gate_exact_skip_record_for …)")` the inner `exit` is the INNER
# substitution's status and the outer one reports the ESCAPER's 0, so
# the refused text still yields a pattern (`^HOME:[0-9]+:$`, matching no
# record at all) and the gate reads its own diagnosis, then the
# un-skipped record, then a second diagnosis under it.
gate_exact_skip_pattern_for() {
  local view=$1 home=$2
  shift 2
  local t rec anchor
  local -a alts=()
  anchor=$(gate_record_anchor "$home")
  for t in "$@"; do
    rec=$(gate_exact_skip_record_for "$view" "$t")
    alts+=("$anchor$(gate_ere_escape "$rec")\$")
  done
  gate_ere_alternation "${alts[@]}"
}

gate_exact_skip_pattern() {
  gate_exact_skip_pattern_for "${GATE_EXACT_SKIP_VIEW[*]-}" \
    "$GATE_EXACT_SKIP_HOME" "${GATE_EXACT_SKIP_TEXTS[@]}"
}

# gate_exact_skip_filter — records on stdin, the skipped ones dropped.
# The pattern is captured in a statement of its own, which is the first
# of the two routes in §"A refusal a substitution would swallow".
gate_exact_skip_filter() {
  local pat
  pat=$(gate_exact_skip_pattern)
  gate_grep -vE "$pat"
}

# THE SKIP'S SUBJECT, proved before the scan that depends on it.
#
# `gate_grep`, NOT a `grep -qxF` PREDICATE. A predicate reads exit 2 — a
# `grep` that could not search — as "the text is not there", and answers
# with the drift diagnosis over a tree it never read. `gate_grep`
# diagnoses that case as itself and leaves this function only through a
# message that is true.
gate_exact_skip_subject() {
  local t found
  [ -f "$GATE_EXACT_SKIP_HOME" ] || \
    gate_home_gone_refusal "$GATE_EXACT_SKIP_HOME" "$GATE_EXACT_SKIP_REPAIR"
  for t in "${GATE_EXACT_SKIP_TEXTS[@]}"; do
    # THE CAPTURE IS ITS OWN STATEMENT, not a substitution inside the
    # test: `[ -z "$(gate_grep …)" ]` reads a matcher that DIED as an
    # empty result, which is the drift diagnosis printed over a file
    # nothing read. As an assignment the failure is the statement's, so
    # errexit ends the gate on `gate_grep`'s own message instead.
    found=$(gate_grep -xF -e "$t" "$GATE_EXACT_SKIP_HOME")
    if [ -z "$found" ]; then
      gate_error "$(gate_name): $GATE_EXACT_SKIP_SUBJECT no longer in $GATE_EXACT_SKIP_HOME verbatim. $GATE_EXACT_SKIP_REPAIR"
      exit 1
    fi
  done
}

# --- WHERE A TEST-ONLY MODULE LIVES -----------------------------------
#
# A module whose `mod` declaration is `#[cfg(test)]`-gated is test-only
# code that happens to live in its own file, and the reader's per-item
# skip cannot see across files. Resolved from the declaration rather
# than from a list of names, so a new one needs no edit — and resolved
# HERE, beside the reader, because three gates ask this question and a
# resolution answered per caller drifts per caller: a textual reading
# names the sibling `dir/x.rs` for every declarer, which is rustc's
# answer only in a crate root or a `mod.rs`.
#
# THE RESOLUTION IS RUSTC'S, and nothing else resolves both directions at
# once. `mod bar;` names the SIBLING `dir/bar.rs` (or `dir/bar/mod.rs`)
# only when the declaring file is a crate root or a `mod.rs`; declared in
# any other file `dir/foo.rs` it names `dir/foo/bar.rs` (or
# `dir/foo/bar/mod.rs`); an enclosing inline `mod y { … }` adds `y/` to
# whichever of those two the declarer chooses; and a `#[path = "P"]`
# attribute overrides the file name with `P`, relative to the declaring
# file's directory at top level and to the inline module's directory
# inside one. Reading every declaration as a sibling drops the production
# `dir/bar.rs` from the scan because an unrelated file declared a test
# module of its name, and scans the test module that was actually
# declared as production.
#
# ROOTNESS IS READ FROM THE BASENAME, which is a proxy for what Cargo
# actually says: a `[[bin]]` or `[lib]` `path =` can make any name a
# crate root. The tree's one root outside the three names —
# `crates/viewer/src/bin/viewer.rs` — declares no module at all, so the
# proxy decides nothing today; a root named otherwise that declares a
# gated module would be resolved as a non-root and mount its module one
# directory too deep.
#
# WHERE THIS READER IS BLIND, each with the direction it errs in:
#
#   * A DECLARATION SPLIT OVER LINES (`mod` and its name on separate
#     ones) is not matched by the raw narrowing below, which is
#     line-scoped, so a file whose only gated declaration takes that
#     shape never becomes a candidate and its module file is scanned as
#     production. OVER-SCAN — a false red, not a silent hole. Once the
#     file IS a candidate the same spelling is refused loudly instead.
#   * `#[cfg_attr(…, path = "…")]` is not read as a mount, so the
#     declaration falls through to the positional rule. BOTH DIRECTIONS
#     at once: the positional path is excluded though nothing mounts
#     there (under-scan if production code sits at it) and the real
#     target is scanned as production (over-scan).
#   * A DECLARATION WRITTEN BY A MACRO or pulled in by `include!` is
#     invisible to the shared reader, so its module file is scanned as
#     production. OVER-SCAN.

# A relative path with its `.` and `..` segments taken out. An exclusion
# is matched against the scan set as text, so an unnormalised
# `crates/mesh/src/../tests/common/x.rs` excludes nothing at all — a
# silent no-op wearing the shape of an exclusion.
gate_norm_path() {
  printf '%s' "$1" | awk -F/ '
    {
      n = 0
      for (i = 1; i <= NF; i++) {
        if ($i == "" || $i == ".") continue
        if ($i == ".." && n > 0 && seg[n] != "..") { n--; continue }
        seg[++n] = $i
      }
      out = ""
      for (i = 1; i <= n; i++) out = (i == 1) ? seg[i] : out "/" seg[i]
      print out
    }'
}

# WHERE A GATED DECLARATION MOUNTS, read from the CODE-ONLY view that
# `gate_rust_code` already builds — comments and string bodies are gone
# before this sees a line, so no comment rule is re-minted beside the
# shared reader's. One pass over the declaring file carries the three
# things the statement view drops:
#
#   * `{` VS `;`. An inline `mod x { … }` declares no file at all, and
#     the statement view cuts at both delimiters, so an inline module and
#     a file declaration arrive as the same record.
#   * THE ENCLOSING INLINE-MODULE CHAIN. `mod y { #[cfg(test)] mod x; }`
#     mounts at `y/x.rs`; read as top-level it excludes the unrelated
#     production `x.rs` instead, which is the unsafe direction.
#   * WHERE a `#[path]` attribute sits. Its payload is a string literal
#     and this view blanks it, so only the raw line can supply it — the
#     line, the occurrence on it and how many the code view sees there
#     are named here, so the raw read is one line long and cannot pick up
#     a mount the code view does not have.
#
# `gate_declaration_shapes LINE:NAME:FILE...` answers every declaration
# in ONE pass over the files that carry them, one query each (the
# declaration's statement line, module name and file). The module chain
# and the brace depth are a property of the file, the same whichever
# declaration is asked about; what is per declaration is when it is
# reached and the `#[path]` it carries, so each query keeps those and is
# answered at the first delimiter after its own name, exactly where a
# pass for it alone would stop.
#
# Prints `N|KIND|CHAIN|PATH_LINE|PATH_INDEX|PATH_COUNT` for each query
# placed, N its place among the arguments, from 0 — `|` and not a tab,
# because a tab is IFS whitespace and `read` folds a run of it, so an
# empty CHAIN would shift every field after it by one.
# KIND is `attr` (a `#[path]` mount), `default` (rustc's positional
# rule), `inline` (no file) or `refuse` (an enclosing brace that is not a
# module, where rustc mounts a non-inline module only through `#[path]`).
# CHAIN is the enclosing module names, `/`-joined. NO LINE for a query
# means the code view does not place the declaration the statement view
# reported — also a refusal, and the caller says so.
gate_declaration_shapes() {
  local decl file
  local -a files=()
  local -A seen=()
  for decl in "$@"; do
    file=${decl#*:}; file=${file#*:}
    [ -z "${seen[$file]+set}" ] || continue
    seen[$file]=1
    files+=("$file")
  done
  gate_rust_code "${files[@]}" \
    | gate_record_awk '
    # THE ANSWER IS HELD TO `END`, NOT PRINTED AND EXITED ON. This `awk`
    # reads a pipe, and exiting at the last declaration closes it while
    # the shared reader upstream is still writing: that write fails, the
    # reader dies of it, and `pipefail` reports a pipeline that did its
    # job as a pipeline that broke. Whether it lands is a race between
    # two processes, which is the worst way for a gate to be wrong —
    # green on one machine and red on the next over the same tree.
    #
    # The queries come first, one line each; the records follow on stdin.
    function enter(f,   i, qf) {
      file = f; depth = 0; pending = ""
      nq = split(asked[f], q, " "); live = nq
    }
    function emit(n, kind,   i, c) {
      done[n] = 1; live--
      c = ""
      for (i = 1; i <= depth; i++) {
        if (chain[i] == "") { out[n] = "refuse||0|0|0"; return }
        c = (c == "") ? chain[i] : c "/" chain[i]
      }
      out[n] = sprintf("%s|%s|%d|%d|%d", kind, c, pline[n], pidx[n], pcount[n])
    }
    FILENAME == ARGV[1] {
      match($0, /^[0-9]+:/); start[total + 0] = substr($0, 1, RLENGTH - 1) + 0
      rest = substr($0, RLENGTH + 1); at = index(rest, ":")
      name[total + 0] = substr(rest, 1, at - 1); f = substr(rest, at + 1)
      asked[f] = asked[f] " " (total + 0); total++
      next
    }
    {
      if (!gate_record_split($0)) next
      if (GR_FILE != file) enter(GR_FILE)
      if (live == 0) next
      s = GR_TEXT
      ln = GR_LINE + 0
      k = 0; t = s
      if (index(s, "path") > 0)
        while (match(t, /#\[[ \t]*path[ \t]*=/)) { k++; t = substr(t, RSTART + RLENGTH) }
      if (k > 0)
        for (i = 1; i <= nq; i++) {
          n = q[i]
          if (!done[n] && ln >= start[n] && pline[n] == 0) { pline[n] = ln; pidx[n] = 1; pcount[n] = k }
        }
      # From one delimiter or `mod NAME` to the next: nothing between
      # them decides anything.
      before = ""
      while (match(s, /[{};]|mod[ \t]+[A-Za-z_][A-Za-z0-9_]*/)) {
        c = substr(s, RSTART, 1); w = substr(s, RSTART, RLENGTH)
        if (RSTART > 1) before = substr(s, RSTART - 1, 1)
        if (c == "{") {
          for (i = 1; i <= nq; i++) { n = q[i]; if (!done[n] && want[n]) emit(n, "inline") }
          depth++; chain[depth] = pending; pending = ""
        } else if (c == ";") {
          for (i = 1; i <= nq; i++) { n = q[i]; if (!done[n] && want[n]) emit(n, pline[n] > 0 ? "attr" : "default") }
          pending = ""
        } else if (c == "}") {
          # The declaration was found and neither delimiter followed it —
          # a shape this reader cannot place, so it says nothing and the
          # caller refuses.
          for (i = 1; i <= nq; i++) { n = q[i]; if (!done[n] && want[n]) { done[n] = 1; live--; out[n] = "" } }
          if (depth > 0) { chain[depth] = ""; depth-- }
          pending = ""
        } else if (before ~ /[A-Za-z0-9_]/) {
          before = "m"; s = substr(s, RSTART + 1); continue
        } else {
          nx = RSTART + RLENGTH
          sub(/^mod[ \t]+/, "", w)
          pending = w
          for (i = 1; i <= nq; i++) { n = q[i]; if (!done[n] && ln >= start[n] && w == name[n]) want[n] = 1 }
          before = substr(s, nx - 1, 1); s = substr(s, nx)
          continue
        }
        before = c; s = substr(s, RSTART + 1)
      }
    }
    END { for (n = 0; n < total; n++) if (out[n] != "") print n "|" out[n] }' <(printf '%s\n' "$@") -
}

# THE MOUNT'S PAYLOAD, from the one raw line the code view named. This
# one reads the file directly rather than a pipe, so stopping at that
# line closes nothing behind it. Prints
# nothing when that line does not carry the same attributes the view saw
# — a `#[path]` written inside a comment beside a live one, or a payload
# that is not a string literal on that line — because a payload the two
# views disagree about is not a decision.
gate_path_payload() {
  awk -v ln="$2" -v idx="$3" -v want="$4" '
    NR == ln {
      k = 0; s = $0; p = ""
      while (match(s, /#\[[ \t]*path[ \t]*=[ \t]*"[^"]*"/)) {
        k++
        if (k == idx) {
          p = substr(s, RSTART, RLENGTH)
          sub(/^[^"]*"/, "", p); sub(/"$/, "", p)
        }
        s = substr(s, RSTART + RLENGTH)
      }
      if (k == want) print p
      exit
    }' "$1"
}

# A refusal, and it is loud in the one way that crosses the boundary it
# is written behind: `gate_test_only_mounts` is read through a process
# substitution, so an `exit` here cannot fail the caller and the list
# printed so far would be read as the whole answer. The marker is what
# `gate_production_sources` checks the moment the list is in.
gate_refuse_declaration() {
  gate_error "$(gate_name): $1 — that is not a pass"
  : >> "$GATE_MATCHER_FAILED"
  exit 1
}

# gate_test_only_mounts FILE... — the set of test-only files and
# directories the given sources mount, one entry per line: a FILE entry
# is a whole path, a DIRECTORY entry ends in `/` and is a path prefix.
gate_test_only_mounts() {
  local file line name shape kind chain pline pidx pcount
  local base payload target n narrowed=() cands=()
  [ $# -gt 0 ] || return 0
  if gate_view_cache_applies && [ -f "$GATE_VIEW_CACHE/mounts.key" ] \
      && [ "$(gate_view_cache_mounts_key "$@" 2>/dev/null)" = "$(cat "$GATE_VIEW_CACHE/mounts.key")" ]; then
    cat "$GATE_VIEW_CACHE/mounts.out" \
      || gate_refuse_declaration "GATE_VIEW_CACHE=$GATE_VIEW_CACHE keys a mount set it does not hold"
    return 0
  fi
  # TWO STAGES, because reading every source twice costs more than any
  # gate here is worth: raw `grep` narrows to the handful of files that
  # carry both a test-only attribute and a `mod` declaration, and only
  # those are read properly. A file that fails the raw narrowing carries
  # no test-only `cfg` text at all, so it cannot carry a gated
  # declaration.
  #
  # The declaration is matched over the STATEMENT view, which is what
  # makes `#[cfg(test)] mod probes;` on ONE line and the same split over
  # two the same record — a line-scoped narrowing sees only the split
  # one, and cries wolf on the other.
  #
  # NO `xargs` BETWEEN THE STAGES. `xargs` reports 123 for any child that
  # exited 1-125, which folds `grep`'s "nothing matched" and its "I could
  # not search" into one status before anything here can tell them apart.
  # The narrowed list is small by construction, so the second stage takes
  # it as arguments.
  mapfile -t narrowed < <(gate_grep -lE "$GATE_CFG_TEST_RE" "$@")
  if [ "${#narrowed[@]}" -gt 0 ]; then
    mapfile -t cands < <(gate_grep -lE '(^|[[:space:]])mod [a-z_][a-z0-9_]*;' "${narrowed[@]}")
  fi
  [ "${#cands[@]}" -gt 0 ] || return 0
  # `LINE:NAME:FILE`, AND THE ORDER IS THE POINT. The path is the one
  # field of the three that may carry a `:` (§"THE COLUMNS OF A RECORD"),
  # so it goes LAST, where `read` hands the remainder — colons included
  # — to the final name and no reading is needed to recover it. The two
  # fields before it are a line number and a `mod` name, neither of
  # which can hold a colon by the shapes that produced them.
  local -a decls=()
  local -a shapes=()
  local answer answers
  # THE NARROWING IS THE DECLARATION'S TAIL AND NOTHING ELSE. It used to
  # be `-oE "$GATE_RECORD_PREFIX_RE.*[[:space:]]mod …$"`, which is the
  # record prefix asked to say where the FILE column ends: a record from
  # a colon-carrying path matched nowhere, `-oE` emitted nothing, the
  # declaration was never registered and every gate that narrows read
  # the subtree it mounts as production. What the anchor added over the
  # tail was a shape every record of every view already has, so the
  # filter loses nothing by dropping it and the columns come from the
  # one reading after it.
  mapfile -t decls < <(gate_rust_code --statements "${cands[@]}" \
    | gate_grep -E "$GATE_CFG_TEST_RE" \
    | gate_grep -vE "$GATE_CFG_TEST_NOT_RE" \
    | gate_grep -E "[[:space:]]mod [a-z_][a-z0-9_]*\$" \
    | gate_record_awk '
        gate_record_split($0) {
          name = GR_TEXT
          sub(/^.*[[:space:]]mod[[:space:]]+/, "", name)
          print GR_LINE ":" name ":" GR_FILE
        }')
  [ "${#decls[@]}" -gt 0 ] || return 0
  # A READER THAT DIED IS NOT AN ANSWER either, and captured in a command
  # substitution it would otherwise die under errexit with its status
  # thrown away and no diagnosis at all.
  if ! answers=$(gate_declaration_shapes "${decls[@]}"); then
    gate_refuse_declaration "reading the files that declare a test-only module, to place it, failed, so where those modules live was not decided"
  fi
  while IFS= read -r answer; do
    [ -z "$answer" ] || shapes[${answer%%|*}]=${answer#*|}
  done <<<"$answers"
  for n in "${!decls[@]}"; do
    IFS=: read -r line name file <<<"${decls[$n]}"
    shape=${shapes[$n]:-}
    IFS='|' read -r kind chain pline pidx pcount <<<"$shape"
    case "$kind" in
      inline) continue ;;
      refuse)
        gate_refuse_declaration "$file:$line declares mod $name inside a brace that is not a module, where rustc mounts a non-inline module only through #[path]; where that module lives was not decided" ;;
      attr|default)
        case "${file##*/}" in
          mod.rs|lib.rs|main.rs) base=${file%/*} ;;
          *) base=${file%.rs} ;;
        esac
        if [ "$kind" = attr ]; then
          # A top-level `#[path]` is relative to the declaring file's
          # DIRECTORY whatever the file is named; inside an inline
          # module it is relative to that module's directory, which is
          # the positional base plus the chain.
          [ -n "$chain" ] || base=${file%/*}
          [ -z "$chain" ] || base=$base/$chain
          payload=$(gate_path_payload "$file" "$pline" "$pidx" "$pcount") || payload=
          if [ -z "$payload" ]; then
            gate_refuse_declaration "$file:$line mounts mod $name with a #[path] whose payload line $pline does not read back as the code view sees it, so where that module lives was not decided"
          fi
          target=$(gate_norm_path "$base/$payload")
        else
          [ -z "$chain" ] || base=$base/$chain
          target=$base/$name.rs
        fi ;;
      *)
        gate_refuse_declaration "$file:$line declares mod $name in the statement view and the code view does not place it, so where that module lives was not decided" ;;
    esac
    # A declaration resolving onto its own declarer (`mod lib;` in
    # `lib.rs`) names no other file, and excluding the declarer takes
    # the whole tree with it. The directory form stays: `dir/lib/mod.rs`
    # is a different file and a real resolution of that declaration.
    [ "$target" = "$file" ] || printf '%s\n' "$target"
    printf '%s\n' "${target%.rs}/"
  done
}

# gate_filter_test_only_paths PATH... — the paths `GATE_TEST_ONLY_MOUNTS`
# does not name, in the order given. THE MOUNTS COME THROUGH THE GLOBAL
# AND THE PATHS AS ARGUMENTS, which is not the shape of the resolver
# above it: two lists cannot both be argv, and a shell separator between
# them is one more thing to get wrong at the two call sites there are.
# The asymmetry is real, so it is named: the mounts are ONE answer per
# gate run, resolved once by `gate_production_sources` and left in the
# global; the paths are the caller's question, and vary per call.
#
# AN EXCLUSION IS A PATH, NOT A SUBSTRING, and that is why this is a
# comparison rather than a `grep -F` over the list: `-F` matches anywhere
# in the line, so an excluded `foo/bar.rs` also takes `foo/bar.rs_old.rs`,
# and an excluded `crates/p/src/foo/bar.rs` takes a
# `crates/q/src/crates/p/src/foo/bar.rs` under another crate. A file
# entry is the WHOLE path; a directory entry is a path PREFIX, which is
# what its trailing `/` says. Nothing here can fail to run, so nothing
# here needs the marker.
gate_filter_test_only_paths() {
  # A DIRECTORY ENTRY can only be a prefix of a path that ENDS AT ONE OF
  # THE PATH'S OWN `/`s, so each path asks after those few prefixes and
  # its whole self, rather than comparing against every entry: the
  # answer is the same, and the cost is the path's depth, not the size
  # of the mount set. It stays in the shell, so it has no reader to lose.
  local f e p rest skip empty=false keep=()
  local -A file=() dir=()
  for e in ${GATE_TEST_ONLY_MOUNTS[@]+"${GATE_TEST_ONLY_MOUNTS[@]}"}; do
    if [ -z "$e" ]; then empty=true
    elif [ "${e%/}" != "$e" ]; then dir["$e"]=1
    else file["$e"]=1
    fi
  done
  for f in "$@"; do
    if [ -z "$f" ]; then
      [ "$empty" = true ] || keep+=("$f")
      continue
    fi
    [ -z "${file["$f"]+set}" ] || continue
    skip=false p= rest=$f
    while [[ $rest == */* ]]; do
      p+=${rest%%/*}/; rest=${rest#*/}
      if [ -n "${dir["$p"]+set}" ]; then skip=true; break; fi
    done
    [ "$skip" = true ] || keep+=("$f")
  done
  [ "${#keep[@]}" -eq 0 ] || printf '%s\n' "${keep[@]}"
}

# gate_production_sources — `GATE_SOURCE_FILES` less the test-only
# mounts, in `GATE_PRODUCTION_FILES`, with `GATE_SCAN_FILES` counting
# what the gate will actually read. Both refusals below are the caller's
# boundary and not a convenience: a gate that does not know which files
# are its subject has not cleared any of them.
gate_production_sources() {
  mapfile -t GATE_TEST_ONLY_MOUNTS < <(gate_test_only_mounts "${GATE_SOURCE_FILES[@]}")
  # THE BOUNDARY, READ BEFORE ANY GUARD READS THE LIST. The resolver
  # prints its answer only once it is complete, so a refusal inside it
  # arrives here as an EMPTY list — the same shape a tree of nothing but
  # test-only sources has, and the guard below would then answer a
  # question nobody asked, with the true diagnosis scrolled off above it.
  # The marker is what crosses the process substitution; the status
  # cannot.
  if [ -e "$GATE_MATCHER_FAILED" ]; then
    rm -f "$GATE_MATCHER_FAILED"
    gate_error "$(gate_name): the scan's file set was not decided (diagnosed above), so what it does not contain is unknown — that is not a pass"
    exit 1
  fi
  mapfile -t GATE_PRODUCTION_FILES < <(gate_filter_test_only_paths "${GATE_SOURCE_FILES[@]}")
  GATE_SCAN_FILES=${#GATE_PRODUCTION_FILES[@]}
  if [ "$GATE_SCAN_FILES" -eq 0 ]; then
    gate_error "$(gate_name): every source under crates/*/src in $PWD is test-only — the gate scanned no production code, which is not a pass"
    exit 1
  fi
}
# The clean fixture every self-test starts from. A gate whose subject is
# not `crates/*/src` overrides this — and one that overrides it only to
# ADD its own subject (an allowlist's file, an anchored skip's home)
# calls `gate_plant_clean_sources` rather than writing these two lines a
# third time.
gate_plant_clean_sources() {
  mkdir -p "$1/crates/clean/src"
  printf 'pub fn identity(x: f64) -> f64 { x }\n' > "$1/crates/clean/src/lib.rs"
}
gate_plant_clean() { gate_plant_clean_sources "$1"; }

# --- THE SELF-TEST HARNESS --------------------------------------------
#
# EVERY CASE RUNS THE GATE AS A REAL SUBPROCESS, and that is the whole
# design. The harness used to run the gate as `if out=$(… gate …)` in
# this process — and bash SUPPRESSES errexit inside an `if` condition,
# which is exactly the condition under which a `set -euo pipefail` gate
# dies at a failing matcher pipeline BEFORE printing its own diagnosis.
# So the old harness passed a gate whose message never prints on a real
# run, and hosted CI reported the failure the gate was written to
# explain as a bare `Process completed with exit code 1`. Fifteen
# self-tests passed and none of them could observe it.
#
# Running the gate the way CI runs it — a subprocess, through `--root` —
# makes a diagnosis lost to errexit FAIL the self-test instead. It
# replaces `gate_selftest_case` rather than sitting beside it: a second
# helper would leave the blind path in place for the other gates.
#
# gate_selftest_assert_diagnosed is the second half and it is not
# cosmetic: `$want` alone can be satisfied by a gate that PRINTS its hit
# lines and then dies before `gate_error`, if the wanted text appears in
# the hits. Requiring the `gate_error` framing means the case is
# satisfied by the diagnosis and not by an echo. Both spellings are
# accepted because both are real: hosted CI sets GITHUB_ACTIONS and gets
# `::error::`, a local run gets `ERROR: `, and CI runs the self-test on
# both halves, so each half exercises its own form.
gate_selftest_assert_diagnosed() {
  case "$2" in
    *"ERROR: "*|*"::error::"*) return 0 ;;
  esac
  printf 'SELFTEST FAILED (%s): the gate exited non-zero WITHOUT a gate_error diagnosis — a matcher that dies under `set -e` before its message looks exactly like this on CI:\n%s\n' \
    "$1" "$2" >&2
  exit 1
}

# gate_selftest_clean — the NEGATIVE CONTROL. Without it a positive
# result proves nothing: a gate that fires on everything would pass a
# plant-only self-test.
gate_selftest_clean() {
  local tmp out
  # THE HARNESS'S OWN TAIL, proved on every gate rather than in a
  # comment: a `--root` the gate cannot enter used to kill it at the
  # `cd`, before it could name itself or say what it had not decided.
  # Every gate calls this function, so every gate carries the case.
  out=$("$0" --root "/nonexistent-gate-root-$$" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1) && out=
  case "$out" in
    *"cannot enter --root"*) ;;
    *) printf 'SELFTEST FAILED: an unreadable --root did not produce a gate diagnosis; a gate that cannot reach its tree must say so:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  # AN EMPTY TREE IS NOT A CLEAN TREE, proved on every gate. This file
  # makes a paragraph of `gate_require_crate_sources` and `gate_require_
  # file`, and a trace of `gate_error` across every self-test in this
  # directory found both of their diagnoses UNREACHED — `gate_plant_clean`
  # always writes a source file, so no fixture ever asked. `lib.sh` says a
  # guard never shown to fire is not a guard; that sentence had not been
  # applied inside this file. The two cases below are the rest of it, and
  # the way to check the claim is the trace, not this comment:
  # instrument `gate_error` to record `BASH_SOURCE`/`BASH_LINENO` AND
  # THE MESSAGE, run every `--selftest`, and diff what fired against the
  # declared population, `grep -nE '(^|[[:space:];&|])gate_error "'
  # scripts/gates/*.sh`.
  #
  # THE MESSAGE IS NOT BELT AND BRACES. A site inside a command
  # substitution reports the line of the ENCLOSING FUNCTION CALL, not
  # its own: bash resets the call stack in the subshell, so
  # `BASH_LINENO` names a line that holds no `gate_error` at all. A
  # line-only trace therefore reports such a site as unreached however
  # many fixtures fire it — and this directory has one, the census's
  # nested-suite refusal. Match a fired message to a site by ALL of the
  # site's literal fragments in ONE message: two sites here share a
  # fragment, so any-of scores one of the pair reached for free.
  tmp=$(mktemp -d)
  if out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate PASSED on an EMPTY tree — a gate that scanned nothing is not a pass\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "an empty tree" "$out"
  # A TREE THAT HAS THE DIRECTORIES AND NONE OF THE FILES IS NOT A
  # CLEAN TREE, and it is a DIFFERENT tree from the empty one above.
  # The empty tree has no `crates/*/src` to glob at all, so it stops at
  # the FIRST of `gate_require_crate_sources`'s two guards and the
  # second — a `crates/*/src` that exists and holds no `.rs` — was
  # reached by no case in this directory. The manifest gates read the
  # same tree the other way: a `crates/` that exists with no
  # `crates/*/Cargo.toml` under it. One fixture, because it is one
  # question — did the gate mistake an empty subject for a clean one.
  tmp=$(mktemp -d)
  mkdir -p "$tmp/crates/scanned/src"
  if out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate PASSED on a tree whose crates/ directories are all EMPTY — a gate that scanned nothing is not a pass\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "a crates/ tree with no files in it" "$out"
  # THE WINDOW VIEW STARTS AT CODE, proved on every gate rather than
  # asserted in the reader's comment. This one is an assertion about the
  # READER and not about the gate around it, because that is where the
  # defect is: every gate reads through this function, and a comment-only
  # line emitted as a record makes the window view report the site below
  # it a second time, one line early. The fixture pins the whole view of
  # a four-line file, so it fails in both directions — a record for the
  # comment line, and a join that stops at it.
  tmp=$(mktemp -d)
  printf 'fn f() {\n    // a comment-only line\n    let x = 1;\n}\n' > "$tmp/win.rs"
  out=$(gate_rust_code --window 2 "$tmp/win.rs" | sed "s#^$tmp/##")
  rm -rf "$tmp"
  if [ "$out" != "win.rs:1: fn f() { let x = 1;
win.rs:3: let x = 1; }
win.rs:4: }" ]; then
    printf 'SELFTEST FAILED: the --window view over a file whose second line holds only a comment is not what the reader claims — a comment-only line is not a record, and a window joins the CODE lines after it:\n%s\n' "$out" >&2
    exit 1
  fi
  # THE MARKER'S OWN GUARD, proved on every gate rather than asserted in
  # its comment. `gate_main` refuses to scan when it cannot create
  # `$GATE_MATCHER_FAILED`, because a marker that cannot be written
  # cannot report a matcher that died — and that guard was itself the
  # thing no fixture had ever reached, which is the sentence this file
  # keeps repeating at other people's guards. The clean fixture is
  # planted so the ONLY reason to fail is the unwritable TMPDIR.
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  if out=$(TMPDIR="$tmp/no-such-tmpdir" "$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate PASSED with an unwritable TMPDIR — the marker a dead matcher writes could not have been created, so the green means nothing\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "an unwritable TMPDIR" "$out"
  case "$out" in
    *"cannot create"*) ;;
    *) printf 'SELFTEST FAILED (an unwritable TMPDIR): the gate failed for some OTHER reason than the marker it could not create:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  # `gate_main`'s OWN no-self-test guard, and the fixture is not a gate
  # in this directory. Every gate here defines a `gate_selftest`, but
  # that is a fact about the DIRECTORY, not about the guard. The guard's
  # subject is anything that
  # sources this file, so six lines of scratch reach it: a `gate`, a
  # `gate_parse_args`, a `gate_main`, and no `gate_selftest`. Written
  # here rather than in one gate because the guard is this file's, so
  # every caller of this function carries it exactly as it carries the
  # unreadable `--root` and the unwritable TMPDIR above.
  tmp=$(mktemp -d)
  {
    printf '#!/usr/bin/env bash\n'
    printf 'set -euo pipefail\n'
    printf '. %s\n' "${BASH_SOURCE[0]}"
    printf 'gate() { gate_ok "nothing"; }\n'
    printf 'gate_parse_args "$@"\n'
    printf 'gate_main\n'
  } > "$tmp/no-selftest.sh"
  if out=$(bash "$tmp/no-selftest.sh" --selftest 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: a script sourcing lib.sh with NO gate_selftest passed --selftest — a guard that has never been shown to fire is not a guard, which is the sentence this file keeps repeating at other guards\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "a caller defining no gate_selftest" "$out"
  case "$out" in
    *"defines no gate_selftest"*) ;;
    *) printf 'SELFTEST FAILED (a caller defining no gate_selftest): it failed for some OTHER reason:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  # THE RECORD SNIPPET WITHOUT ITS CONSTANT, which is the one way the
  # column reading can be reached wrong now that `gate_record_awk` is
  # the way in: a caller that spells the two parts by hand and forgets
  # the env half gets `match(rec, "")`, an empty FILE column for every
  # record, and no complaint at all. The scratch gate runs the awk
  # inside a SUBSTITUTION, whose status its caller never sees, and then
  # calls `gate_ok` — so what has to stop the green is the marker, the
  # way `gate_empty_home_list_case` proves the other substitution-swallowed
  # refusal. Written here rather than in one gate because the snippet is
  # this file's.
  tmp=$(mktemp -d)
  gate_plant_clean_sources "$tmp"
  {
    printf '#!/usr/bin/env bash\n'
    printf 'set -euo pipefail\n'
    printf '. %s\n' "${BASH_SOURCE[0]}"
    cat <<'SH'
gate() {
  gate_require_crate_sources
  local files
  files=$(gate_rust_code "${GATE_SOURCE_FILES[@]}" \
    | awk "$GATE_RECORD_AWK"'{ if (gate_record_split($0)) print GR_FILE }')
  gate_ok "the file column of every record was read"
}
gate_selftest() { :; }
gate_parse_args "$@"
gate_main
SH
  } > "$tmp/no-constant.sh"
  if out=$(bash "$tmp/no-constant.sh" --root "$tmp" 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the record snippet reached WITHOUT GATE_RECORD_LINE_RE passed — an unset constant is `match(rec, "")`, which succeeds at position 1 and hands back an empty FILE column for every record, so the gate decided nothing and said so with a green:\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "the record snippet without its constant" "$out"
  case "$out" in
    *"GATE_RECORD_LINE_RE unset"*) ;;
    *) printf 'SELFTEST FAILED (the record snippet without its constant): it failed for some OTHER reason than the refusal:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  case "$out" in
    *"OK: the file column"*)
      printf 'SELFTEST FAILED (the record snippet without its constant): the gate printed its OK line and failed after it — `gate_ok` is the choke point, and a green printed beside a red is what a CI reader acts on:\n%s\n' "$out" >&2
      exit 1 ;;
  esac
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  if ! out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate FAILED on a clean fixture\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
}

# gate_selftest_case [--also WANT]... WANT PLANTER [ARGS...] — one
# positive case: the clean fixture plus whatever PLANTER writes must
# FAIL, with a gate_error diagnosis containing WANT. The gate body is
# unparameterised apart from its root, so every case exercises the real
# matcher, the scan-target guard, and the diagnostic path.
#
# `--also` IS FOR A DIAGNOSIS THAT CARRIES TWO INDEPENDENT FACTS in
# places a single substring cannot span — the missing home and the
# subject it exempted, say. Each is required of the same output, so a
# message that names the right path with the wrong reason fails here
# instead of reading as a pass.
gate_selftest_case() {
  local -a also=()
  while [ "${1:-}" = --also ]; do also+=("$2"); shift 2; done
  local want=$1; shift
  # THE PLANTER AND ITS ARGUMENTS, captured before the planter runs. The
  # planter NAME alone names the wrong thing at a distance the moment a
  # planter is parameterised: one run per home over a list of seven
  # reports the same word seven times and says nothing about which home
  # it was. The arguments are what distinguish the cases, so they are
  # what the failure line carries — and it names the gate too, because
  # this text is read out of a CI log with every gate's output above it.
  local case_name=$*
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  "$@" "$tmp"
  if out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: %s PASSED on a planted violation (%s)\n%s\n' "$(gate_name)" "$case_name" "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "$case_name" "$out"
  local w
  for w in "$want" ${also[@]+"${also[@]}"}; do
    case "$out" in
      *"$w"*) ;;
      *) printf 'SELFTEST FAILED: %s fired on (%s) with an unexpected message — wanted a diagnosis carrying `%s`:\n%s\n' "$(gate_name)" "$case_name" "$w" "$out" >&2
         exit 1 ;;
    esac
  done
}

# gate_selftest_passes WHAT PLANTER [ARGS...] — gate_selftest_case's
# NEAR-MISS twin, and the case that keeps a widening honest. The only
# passing fixture the harness had was the empty clean tree, which proves
# nothing about a spelling that must not fire; every widened matcher in
# this directory needs a fixture saying where it stops.
gate_selftest_passes() {
  local what=$1; shift
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  "$@" "$tmp"
  if ! out=$("$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the gate FIRED on %s, which is not a violation\n%s\n' "$what" "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
}

# gate_selftest_main_merge ADD WANT RISEN RAISED — a ratchet's own cases for
# a change that merges main into a branch that lacks it (`gate_ratchet`).
# `ADD TREE NAME` adds one site, always to one file (NAME tells apart the
# sites a gate holds by name). Since they parted, main added two and the branch one, so the merge holds three: a rise from the base alone
# (WANT, and RISEN from 1 to 3), and none once main's commit and the fork are
# named. A fourth, the change's own, is RAISED from 3. The fork stands in as a
# second main commit that brings nothing, first in one case and last in the
# other.
gate_selftest_main_merge() {
  local add=$1 want=$2 risen=$3 raised=$4
  local -x GATE_BASE=refs/gate-base GATE_MERGED_MAIN="" GATE_FORK=""
  gate_selftest_case --also "$risen" "$want" gate_plant_main_merge "$add"
  GATE_FORK=refs/gate-fork
  GATE_MERGED_MAIN="refs/gate-fork refs/gate-main"
  gate_selftest_passes "sites main and the branch each added, merged" gate_plant_main_merge "$add"
  GATE_MERGED_MAIN="refs/gate-main refs/gate-fork"
  gate_selftest_case --also "$raised" "$want" gate_plant_main_merge_raised "$add"
  GATE_FORK=refs/no-such-commit
  gate_selftest_case "named by GATE_MERGED_MAIN or GATE_FORK, is not a commit" gate_plant_main_merge "$add"
  gate_selftest_base_same
  printf '%s selftest OK (a merge of main): sites main and the branch each added are a rise from the branch alone and none once main'"'"'s commit and the fork are named, one more is a rise from their sum, and a commit it cannot read is refused\n' "$(gate_name)"
}

# `gate_base_same`'s own cases, beside the ratchet they stand under: a
# census that skipped the base's half over trees that differ would read any
# rise as none.
gate_selftest_base_same() {
  local tmp case want got
  for case in same:yes outside:yes edited:no untracked:no nested:no unwatched:no; do
    want=${case#*:} case=${case%:*} got=no
    tmp=$(mktemp -d)
    mkdir -p "$tmp/crates/a/src" "$tmp/docs"
    printf 'fn a() {}\n' > "$tmp/crates/a/src/lib.rs"
    git -C "$tmp" init -q
    git -C "$tmp" add -A
    git -C "$tmp" -c user.name=gate -c user.email=gate@localhost commit -qm base
    case $case in
      outside) printf 'x\n' > "$tmp/crates/a/notes" ;;
      untracked) printf 'fn b() {}\n' > "$tmp/crates/a/src/b.rs" ;;
      nested)
        mkdir -p "$tmp/crates/d/src"
        printf 'fn d() {}\n' > "$tmp/crates/d/src/lib.rs"
        git -C "$tmp/crates/d" init -q
        git -C "$tmp/crates/d" add -A
        git -C "$tmp/crates/d" -c user.name=gate -c user.email=gate@localhost commit -qm own ;;
      unwatched) git -C "$tmp" update-index --assume-unchanged crates/a/src/lib.rs ;;&
      edited|unwatched) printf 'fn b() {}\n' >> "$tmp/crates/a/src/lib.rs" ;;
    esac
    if (cd "$tmp" && gate_base_same HEAD 'crates/*/src/**'); then got=yes; fi
    rm -rf "$tmp"
    if [ "$got" != "$want" ]; then
      printf 'SELFTEST FAILED: gate_base_same says %s, wanted %s, of a tree that is: %s\n' "$got" "$want" "$case" >&2
      exit 1
    fi
  done
}

# The fixture's tree committed as refs/gate-fork, the branch from it as
# refs/gate-base and main from it as refs/gate-main; the tree left standing is
# the two merged.
gate_plant_main_merge() {
  local add=$1 tree=$2
  local -a git=(git -C "$tree" -c user.name=gate -c user.email=gate@localhost)
  "${git[@]}" init -q
  "${git[@]}" add -A
  "${git[@]}" commit -q --allow-empty -m fork
  "${git[@]}" update-ref refs/gate-fork HEAD
  "$add" "$tree" branch
  "${git[@]}" add -A
  "${git[@]}" commit -q --allow-empty -m "the branch adds a site"
  "${git[@]}" update-ref refs/gate-base HEAD
  "${git[@]}" checkout -q --detach refs/gate-fork
  "$add" "$tree" main
  "$add" "$tree" main-too
  "${git[@]}" add -A
  "${git[@]}" commit -qm "main adds two"
  "${git[@]}" update-ref refs/gate-main HEAD
  "$add" "$tree" branch
}

gate_plant_main_merge_raised() {
  gate_plant_main_merge "$@"
  "$1" "$2" own
}

# --- THE RESOLVER'S OWN CASES -----------------------------------------
#
# WHY THEY LIVE HERE AND NOT IN ONE GATE. The resolution has one home,
# so one gate's fixtures prove the RESOLVER; what no fixture of one
# gate's can prove is that the gate BESIDE it is wired to the answer. A
# gate whose exclusion could be deleted outright with its self-test
# still green has no evidence for that exclusion — the sentence this
# file keeps repeating at other people's guards — so every caller of
# `gate_production_sources` runs these and carries all of them.
#
# THE GATE SUPPLIES ONE THING, its own breach: `PLANT FILE` APPENDS a
# line the gate fires on to FILE, whose directory exists. Everything
# else here is module plumbing, which is the same text for every caller.
# A file that must be READ and stay quiet is planted EMPTY rather than
# with benign code, so a case that fires can only have fired from the
# file it is about.
gate_plant_home_ungated() {
  mkdir -p "$2/crates/planted/src"
  printf 'mod probes;\n' > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/probes.rs"
}

# `any(test, …)` is NOT test-only: an `any(debug_assertions, test, …)`
# module is every debug build, so its code is production code.
gate_plant_home_any_gated() {
  mkdir -p "$2/crates/planted/src"
  printf '#[cfg(any(debug_assertions, test))]\nmod probes;\n' \
    > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/probes.rs"
}

# A DECLARATION THAT RESOLVES ONTO ITS OWN DECLARER excludes nothing:
# `mod lib;` in `lib.rs` names the file it is written in, and dropping
# that file would take a whole crate out of the scan on the strength of
# one line.
gate_plant_home_self_naming() {
  mkdir -p "$2/crates/planted/src"
  printf '#[cfg(test)]\nmod lib;\n' > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/lib.rs"
}

# THE UNDER-SCAN DIRECTION, and it is the silent one: `bar.rs` is
# production code that no declaration gates, while the module `foo.rs`
# declares lives at `foo/bar.rs`. Resolving the declaration to the
# SIBLING drops this file from the scan entirely and its breach is never
# read — the file at the resolved path is empty, so only the sibling can
# decide this case.
gate_plant_home_production_sibling() {
  mkdir -p "$2/crates/planted/src/foo"
  printf 'mod bar;\nmod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(test)]\nmod bar;\n' > "$2/crates/planted/src/foo.rs"
  : > "$2/crates/planted/src/foo/bar.rs"
  "$1" "$2/crates/planted/src/bar.rs"
}

# AN INLINE `mod x { … }` DECLARES NO FILE. The statement view cuts at
# `{` and `;` alike, so an inline test module reaches the matcher as the
# same record a file declaration does — and read as one it excludes a
# production file that has nothing to do with it.
gate_plant_home_inline_beside_named_file() {
  mkdir -p "$2/crates/planted/src/foo"
  printf 'mod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf 'mod bar;\n#[cfg(test)]\nmod probes {\n    fn t() {}\n}\n' \
    > "$2/crates/planted/src/foo.rs"
  "$1" "$2/crates/planted/src/foo/probes.rs"
}

# AN INLINE MODULE IN A CRATE ROOT, which the non-root rule never
# reaches: here the inline check is the only thing standing between
# `mod probes { … }` and the production `probes.rs` beside it.
gate_plant_home_inline_in_a_root() {
  mkdir -p "$2/crates/planted/src"
  printf 'mod other;\n#[cfg(test)]\nmod probes {\n    fn t() {}\n}\n' \
    > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/probes.rs"
}

# A GATED DECLARATION INSIDE AN INLINE MODULE mounts under that module:
# `mod y { #[cfg(test)] mod x; }` in a crate root is `y/x.rs`, so the
# top-level `x.rs` beside it is production code and has to be read.
gate_plant_home_nested_sibling() {
  mkdir -p "$2/crates/planted/src/y"
  printf 'mod x;\npub mod y {\n    #[cfg(test)]\n    mod x;\n}\n' \
    > "$2/crates/planted/src/lib.rs"
  : > "$2/crates/planted/src/y/x.rs"
  "$1" "$2/crates/planted/src/x.rs"
}

# AN EXCLUSION IS A PATH, NOT A SUBSTRING. `foo/bar.rs.rs` is a different
# file from the excluded `foo/bar.rs` and it is production code; a
# substring filter drops it with the module it merely starts with.
gate_plant_home_extends_an_exclusion() {
  mkdir -p "$2/crates/planted/src/foo"
  printf 'mod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(test)]\nmod bar;\n' > "$2/crates/planted/src/foo.rs"
  : > "$2/crates/planted/src/foo/bar.rs"
  "$1" "$2/crates/planted/src/foo/bar.rs.rs"
}

# EVERY SOURCE EXCLUDED, WITH NO CYCLE IN THE TREE ITSELF. A crate root
# resolves its declarations as siblings, so two roots in one directory
# each declaring a test module of the OTHER's name exclude each other:
# the production list comes back empty and the guard fires. Neither
# declaration names its own file, which is the case above it covers.
# The one case that plants no breach: what it is about is the tree
# having no production file left, so its argument is the root alone.
gate_plant_home_every_source_excluded() {
  # THE SOURCES ARE CLEARED FIRST, and that is what makes this case
  # right for every caller rather than for the default fixture alone.
  # `gate_plant_clean` belongs to the GATE, and a gate whose skip has
  # homes plants them — the exact-skip contract above asks it to — so a
  # planter that excluded only the two files `gate_plant_clean_sources`
  # writes left those homes production, the tree still had a source to
  # scan, and the refusal this case is about could not fire. Clearing
  # rather than enumerating means no caller has to hand its home list
  # over, and none has to override this planter to stay correct.
  mkdir -p "$1/crates/clean/src"
  find "$1"/crates/*/src -type f -name '*.rs' -delete
  printf '#[cfg(test)]\nmod main;\n' > "$1/crates/clean/src/lib.rs"
  printf '#[cfg(test)]\nmod lib;\n' > "$1/crates/clean/src/main.rs"
}

# WHERE THE RAW READER STOPS, and it stops LOUDLY. `mod` and its name on
# separate lines are one statement to the code view and no `mod NAME;`
# line to the raw one, so the mount point is not decided — and a gate
# that cannot decide where a module lives has not cleared the tree.
# (The file needs a `mod x;` of its own to reach this stage at all: the
# raw narrowing is line-scoped, so a lone split declaration is invisible
# and its file is scanned as production.)
gate_plant_home_split_declaration() {
  mkdir -p "$2/crates/planted/src"
  printf 'mod other;\n#[cfg(test)]\nmod\nbar;\n' > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/bar.rs"
}

# The module file a gated declaration in a ROOT names — the two-line
# spelling and the one-line one, which are the same declaration and were
# read as different ones by a line-scoped resolver.
gate_plant_home_gated_two_line() {
  mkdir -p "$2/crates/planted/src"
  printf '#[cfg(test)]\nmod probes;\n' > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/probes.rs"
}

gate_plant_home_gated_one_line() {
  mkdir -p "$2/crates/planted/src"
  printf '#[cfg(test)] mod probes;\n' > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/probes.rs"
}

# THE OVER-SCAN DIRECTION: the file the declaration actually names.
# `#[cfg(test)] mod bar;` inside `foo.rs` is `foo/bar.rs`, so this is
# test-only code and reading it as production is crying wolf.
gate_plant_home_in_declarer_directory() {
  mkdir -p "$2/crates/planted/src/foo"
  printf 'mod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(test)]\nmod bar;\n' > "$2/crates/planted/src/foo.rs"
  "$1" "$2/crates/planted/src/foo/bar.rs"
}

# `all(test, …)` IS TEST-ONLY, and this is the case the two-stage
# narrowing can lose. The first stage reads whole files to find the
# handful worth reading properly, and a stage that looked for the
# LITERAL `#[cfg(test)]` never offers this declarer to the second: the
# file drops out before anything places its module, and the module is
# scanned as production. Both stages ask the one question
# `GATE_CFG_TEST_RE` spells, and this is where that is proved — the
# declarer is a non-root, so the breach also has to be found at
# `dir/foo/m.rs` rather than beside it.
gate_plant_home_all_gated_in_declarer_directory() {
  mkdir -p "$2/crates/planted/src/foo"
  printf 'mod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(all(test, feature = "probe"))]\nmod m;\n' \
    > "$2/crates/planted/src/foo.rs"
  "$1" "$2/crates/planted/src/foo/m.rs"
}

# A `#[path]` MOUNT overrides both positional rules, relative to the
# declaring file's own directory — and the tree has live ones, so a
# resolver without it re-mints the over-scan it just fixed. The dead
# mount above the live one is why the attribute is LOCATED in the
# code-only view and only its payload read from the raw line: a reader
# that went to the raw text for both would follow `decoy.rs` and exclude
# nothing that exists.
gate_plant_home_path_attribute() {
  mkdir -p "$2/crates/planted/src"
  printf 'mod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(test)]\n// #[path = "decoy.rs"]\n#[path = "bar_impl.rs"]\nmod bar;\n' \
    > "$2/crates/planted/src/foo.rs"
  "$1" "$2/crates/planted/src/bar_impl.rs"
}

# THE DIRECTORY FORM of the same resolution: `mod bar;` names
# `foo/bar.rs` OR `foo/bar/mod.rs`, and a module big enough to be a
# directory is exactly the test module a gate would otherwise scan whole.
gate_plant_home_directory_form() {
  mkdir -p "$2/crates/planted/src/foo/bar"
  printf 'mod foo;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(test)]\nmod bar;\n' > "$2/crates/planted/src/foo.rs"
  "$1" "$2/crates/planted/src/foo/bar/mod.rs"
}

# THE INLINE CHAIN, from the other side: the file that declaration really
# mounts is test-only and must stay out of the scan.
gate_plant_home_nested_target() {
  mkdir -p "$2/crates/planted/src/y"
  printf 'pub mod y {\n    #[cfg(test)]\n    mod x;\n}\n' \
    > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/y/x.rs"
}

# A DECLARATION NEAR THE TOP OF A LONG FILE, which is the shape that
# catches a reader that stops reading once it has its answer: the shared
# reader upstream is still writing, its write fails on the closed pipe,
# and `pipefail` turns a declaration the gate DID place into a refusal.
# The file is longer than a pipe buffer on purpose — that is the whole
# difference between the two outcomes, and it is why the same tree could
# pass here and fail on a runner.
gate_plant_home_early_declaration_in_a_long_file() {
  mkdir -p "$2/crates/planted/src"
  {
    printf '#[cfg(test)]\nmod probes;\n'
    seq 4000 | awk '{ printf "pub fn f%s(x: f64) -> f64 { x + %s.0 }\n", $1, $1 }'
  } > "$2/crates/planted/src/lib.rs"
  "$1" "$2/crates/planted/src/probes.rs"
}

# A DECLARER WHOSE OWN PATH CARRIES A COLON, which is legal here and in
# git. Its record is `a:b.rs:2: #[cfg(test)] mod probes`, and every part
# of the resolver reads the FILE column out of it: the narrowing that
# selects the declaration, the shape reader that places it, and the
# split that hands the three columns on. Read to the FIRST colon, that
# record matched the prefix anchor NOWHERE — the declaration was never
# registered, `a:b/probes.rs` stayed in the production set, and a gate
# that scans production code only cried wolf on test-only code. The
# breach goes in the module the declaration mounts, so this case fires
# only if the mount was missed.
gate_plant_home_colon_path_declarer() {
  mkdir -p "$2/crates/planted/src/a:b"
  printf 'mod other;\n' > "$2/crates/planted/src/lib.rs"
  printf '#[cfg(test)]\nmod probes;\n' > "$2/crates/planted/src/a:b.rs"
  "$1" "$2/crates/planted/src/a:b/probes.rs"
}

# gate_selftest_test_module_homes WANT PLANT — every case above, in both
# directions, for one gate. WANT is the fragment that gate's own
# diagnosis carries; PLANT appends its breach to a file.
gate_selftest_test_module_homes() {
  local want=$1 plant=$2
  gate_selftest_case "$want" gate_plant_home_ungated "$plant"
  gate_selftest_case "$want" gate_plant_home_any_gated "$plant"
  gate_selftest_case "$want" gate_plant_home_self_naming "$plant"
  gate_selftest_case "$want" gate_plant_home_production_sibling "$plant"
  gate_selftest_case "$want" gate_plant_home_inline_beside_named_file "$plant"
  gate_selftest_case "$want" gate_plant_home_inline_in_a_root "$plant"
  gate_selftest_case "$want" gate_plant_home_nested_sibling "$plant"
  gate_selftest_case "$want" gate_plant_home_extends_an_exclusion "$plant"
  gate_selftest_case "is test-only — the gate scanned no production code" \
    gate_plant_home_every_source_excluded
  gate_selftest_case "where that module lives was not decided" \
    gate_plant_home_split_declaration "$plant"
  # THE SAME FIXTURE, ASSERTED ON THE OTHER HALF of the refusal: without
  # the marker read in `gate_production_sources` the list arrives empty
  # and the every-source guard answers instead, with a diagnosis that is
  # false about the tree.
  gate_selftest_case "the scan's file set was not decided" \
    gate_plant_home_split_declaration "$plant"
  gate_selftest_passes "a breach in the module file a gated declaration names" \
    gate_plant_home_gated_two_line "$plant"
  gate_selftest_passes "the same, declared on one line" \
    gate_plant_home_gated_one_line "$plant"
  gate_selftest_passes "a breach in the module file a non-root declarer actually names" \
    gate_plant_home_in_declarer_directory "$plant"
  gate_selftest_passes "a breach in the module file an all(test, …) declaration names, which the raw narrowing must offer the resolver" \
    gate_plant_home_all_gated_in_declarer_directory "$plant"
  gate_selftest_passes "a breach in the module file a #[path] attribute mounts" \
    gate_plant_home_path_attribute "$plant"
  gate_selftest_passes "a breach in the mod.rs of a resolved module directory" \
    gate_plant_home_directory_form "$plant"
  gate_selftest_passes "a breach in the file an inline module's own gated declaration mounts" \
    gate_plant_home_nested_target "$plant"
  gate_selftest_passes "a gated declaration near the top of a file longer than a pipe buffer" \
    gate_plant_home_early_declaration_in_a_long_file "$plant"
  gate_selftest_passes "a breach in the module file a declarer whose own path carries a colon mounts" \
    gate_plant_home_colon_path_declarer "$plant"
  printf '%s selftest OK (test-module homes): places a cfg(test) declaration where rustc mounts it, so a production sibling, a production file under an inline module, a file whose path merely extends an exclusion, an ungated declaration and an any(test, …) one all stay in the scan and red, while the file the declaration names — positional, one-line or two, gated on `test` alone or inside an all(…), #[path]-mounted, directory-form, nested in an inline module or mounted by a declarer whose own path carries a colon — does not; and it REFUSES, with its own diagnosis and never a second false one, a declaration it cannot place, while a declaration it CAN place stays placed however long the file under it runs and a tree whose sources exclude each other is not a clean tree\n' "$(gate_name)"
}

# --- THE ANCHORED SKIP'S OWN CASES ------------------------------------
#
# WHY THEY LIVE HERE AND NOT IN ONE GATE. The mechanism has one home, so
# one gate's fixtures prove the MECHANISM and nothing about the gate
# beside it being wired to the same answer — the reason
# `gate_selftest_test_module_homes` is written here. A copy of these
# cases kept per gate is one edit away from being a copy short. Every
# caller of `gate_exact_skip` runs all of them and carries all of them.
#
# THE PLANTERS TAKE NO ARGUMENT BUT THE TREE: what to plant is the
# declaration, which is already in the globals, so a case cannot plant a
# text the gate does not actually skip.
gate_exact_skip_plant_home() {
  mkdir -p "$1/${GATE_EXACT_SKIP_HOME%/*}"
  printf '%s\n' "${GATE_EXACT_SKIP_TEXTS[@]}" > "$1/$GATE_EXACT_SKIP_HOME"
}

# THE ANCHOR, in the direction that costs something: the ratified text
# at a path that is not its home is not ratified. An unanchored skip
# exempts it, and this is also the fixture a MOVED home produces.
gate_exact_skip_plant_elsewhere() {
  mkdir -p "$1/crates/planted/src"
  printf '%s\n' "${GATE_EXACT_SKIP_TEXTS[@]}" > "$1/crates/planted/src/lib.rs"
}

# The home present and the text gone. Planted EMPTY rather than with
# benign code, so a case that fires can only have fired from the subject
# check.
gate_exact_skip_plant_text_gone() {
  mkdir -p "$1/${GATE_EXACT_SKIP_HOME%/*}"
  : > "$1/$GATE_EXACT_SKIP_HOME"
}

# The home gone. It is REMOVED rather than not planted, because the
# clean fixture of a gate that declares a skip plants it.
gate_exact_skip_plant_home_gone() {
  rm -f "$1/$GATE_EXACT_SKIP_HOME"
}

# THE ESCAPING, PROVED IN BOTH DIRECTIONS AND IN ONE PROCESS. The
# planted cases above cannot see it: they run the gate over trees whose
# only text is the ratified one, and a pattern whose metacharacters went
# in unescaped still matches the text it was built from — it matches
# MORE, which no tree carrying only that text can show. So this case
# builds a pattern from a text of its own and pins which of four
# hand-built records survive the filter's one line. It is the reader's
# own `--window` assertion two sections up, applied to the other thing
# every caller of this file depends on.
#
# THE TEXT IS THE REACHABLE HALF. `[`, `]`, `(`, `)` and `.` inside a
# RATIFIED LINE are what a real skip carries (both live skips carry a
# `+`), and read as a pattern instead of as text they match lines that
# are not the ratified one. THE DECOY IS THAT READING, derived term by
# term: unescaped, `(f64, [f64; 2])` is a group holding `f64, ` and a
# one-character class, so `f64, 6` satisfies it; `(1.0, [2.0, 3.0])` is
# a group holding `1`, ANY character, `0, ` and another one-character
# class, so `1a0, 2` satisfies it; the literal `;` ends both readings.
# THE PATH HALF is reachable too, though not by the flat `metaXrs`
# this case's third record spells: `gate_record_anchor`'s header has
# which paths reach it and which planters hold them. It is pinned here
# because the escaping is one rule over path and text alike.
gate_exact_skip_escaping_case() {
  local home='crates/planted/src/meta.rs'
  local text='pub const K: (f64, [f64; 2]) = (1.0, [2.0, 3.0]);'
  local decoy='pub const K: f64, 6 = 1a0, 2;'
  local out want pat
  # The LINE view, whatever the gate reads: the record is then the text
  # verbatim, so what this case measures is the escaping and not the
  # rendering.
  pat=$(gate_exact_skip_pattern_for '' "$home" "$text")
  want="$home:2:$decoy
crates/planted/src/metaXrs:3:$text
crates/other/src/lib.rs:4:$text"
  out=$(printf '%s\n' \
    "$home:1:$text" \
    "$home:2:$decoy" \
    "crates/planted/src/metaXrs:3:$text" \
    "crates/other/src/lib.rs:4:$text" | gate_grep -vE "$pat")
  if [ "$out" != "$want" ]; then
    printf 'SELFTEST FAILED: the anchored skip built from a text carrying regex metacharacters drops the wrong records — every metacharacter in the text AND in the home path is matched as itself or the skip is wider than the line it names:\nwanted:\n%s\ngot:\n%s\n' \
      "$want" "$out" >&2
    exit 1
  fi
}

# A TEXT THAT IS NOT ONE RECORD ENDS THE GATE, and this case is what
# holds the refusal terminal. It runs the builder in a REAL SUBPROCESS
# with a line after it: a refusal that only printed would let that line
# run, and inside this process an `if` or a `||` would suppress the
# errexit the refusal travels out on — the harness's own reason for
# running every gate as a subprocess, one layer down.
#
# The text is the sealed declaration with a body written onto it, which
# the statement view cuts into two records at the `{`.
gate_exact_skip_two_record_case() {
  local tmp out
  local text='pub trait SpanLocate: sealed::Sealed + Real { fn a(); }'
  tmp=$(mktemp -d)
  {
    printf '#!/usr/bin/env bash\n'
    printf 'set -euo pipefail\n'
    printf '. %s\n' "${BASH_SOURCE[0]}"
    printf 'gate_exact_skip_pattern_for --statements crates/planted/src/lib.rs "$1"\n'
    printf 'printf "PAST THE REFUSAL\\n"\n'
  } > "$tmp/two-records.sh"
  if out=$(bash "$tmp/two-records.sh" "$text" 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: the pattern builder RETURNED a pattern for a text that renders as two records — a skip built from it matches no record at all, and the gate reading it decides nothing:\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "a text that renders as two records" "$out"
  case "$out" in
    *"renders as 2 records"*) ;;
    *) printf 'SELFTEST FAILED (a text that renders as two records): the builder failed for some OTHER reason:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  case "$out" in
    *"PAST THE REFUSAL"*)
      printf 'SELFTEST FAILED (a text that renders as two records): the refusal PRINTED and the line after it still ran — a refusal that is not terminal leaves the gate to red a second time, on the record it failed to skip:\n%s\n' "$out" >&2
      exit 1 ;;
  esac
}

# gate_exact_skip_selftest WANT — the mechanism's cases, for one gate.
# WANT is the fragment that gate's OWN scan diagnosis carries: the
# ratified text is by construction something the gate's matcher fires
# on (a skip for anything else would exempt nothing), so the elsewhere
# case must red through the gate's own message and not through the
# skip's.
gate_exact_skip_selftest() {
  local want=$1
  gate_exact_skip_escaping_case
  gate_exact_skip_two_record_case
  gate_selftest_passes "the ratified text at its own home, which is the anchor in its positive direction" \
    gate_exact_skip_plant_home
  gate_selftest_case "$want" gate_exact_skip_plant_elsewhere
  gate_selftest_case "no longer in $GATE_EXACT_SKIP_HOME verbatim" \
    gate_exact_skip_plant_text_gone
  gate_selftest_case "skip is anchored at a path this tree does not have" \
    gate_exact_skip_plant_home_gone
  printf '%s selftest OK (the anchored exact-text skip): the ratified text at %s passes, the same text at a path that is not its home is an ordinary hit, the home standing with the text gone is the subject check'"'"'s red and the home gone from the tree is a red rather than an abstention; the pattern is built from the plain text once, so a metacharacter in the text or in the path is matched as itself; and a text that is not one record of the view ends the gate at the refusal rather than under it\n' \
    "$(gate_name)" "$GATE_EXACT_SKIP_HOME"
}

# --- THE WHOLE-FILE SKIP'S OWN CASES ----------------------------------
#
# WHY THEY LIVE HERE, and it is the argument the anchored exact-text
# skip's cases make one section up: the mechanism has one home, so a
# copy of these cases kept per gate is one edit away from being a copy
# short. Every caller of `gate_require_homes` runs all of them and
# carries all of them.

# A SUBSTITUTION'S REFUSAL, PROVED TERMINAL — §"A refusal a substitution
# would swallow", planted. `gate_record_anchor_any`'s empty-list refusal
# is reachable no other way, and it is the marker and not the `exit`
# that makes it bite, so the case has to run the SPELLING EVERY CALLER
# USES: a scratch gate in a REAL SUBPROCESS that builds its filter
# inside the substitution and then calls `gate_ok`. A builder called as
# a bare statement would exit terminally and prove nothing, and inside
# this process an `if` would suppress errexit — which is not what
# carries this one anyway. `gate_exact_skip_two_record_case` is the same
# shape at the other builder.
#
# IT IS ABOUT `lib.sh` AND NOT ABOUT ITS CALLER: the scratch gate is
# this case's own, so what a run of it proves is the same fact however
# many gates run it.
gate_empty_home_list_case() {
  local tmp out
  tmp=$(mktemp -d)
  gate_plant_clean_sources "$tmp"
  {
    printf '#!/usr/bin/env bash\n'
    printf 'set -euo pipefail\n'
    printf '. %s\n' "${BASH_SOURCE[0]}"
    printf 'HOMES=()\n'
    printf 'gate() {\n'
    printf '  gate_require_crate_sources\n'
    printf '  local hits\n'
    printf '  hits=$(gate_rust_code "${GATE_SOURCE_FILES[@]}" \\\n'
    printf '    | gate_grep -vE "$(gate_record_anchor_any ${HOMES[@]+"${HOMES[@]}"})")\n'
    printf '  [ -z "$hits" ] || exit 1\n'
    printf '  gate_ok "nothing matched"\n'
    printf '}\n'
    printf 'gate_selftest() { :; }\n'
    printf 'gate_parse_args "$@"\n'
    printf 'gate_main\n'
  } > "$tmp/empty-homes.sh"
  if out=$(bash "$tmp/empty-homes.sh" --root "$tmp" 2>&1); then
    rm -rf "$tmp"
    printf 'SELFTEST FAILED: a gate whose home list is EMPTY passed — the refusal inside `gate_record_anchor_any` is the substitution'"'"'s exit and the expansion discards it, so `grep -vE ""` dropped every record and the gate reported green over a scan it decided nothing about:\n%s\n' "$out" >&2
    exit 1
  fi
  rm -rf "$tmp"
  gate_selftest_assert_diagnosed "an empty home list" "$out"
  case "$out" in
    *"was given no home"*) ;;
    *) printf 'SELFTEST FAILED (an empty home list): the gate failed for some OTHER reason than the refusal:\n%s\n' "$out" >&2
       exit 1 ;;
  esac
  case "$out" in
    *"OK: nothing matched"*)
      printf 'SELFTEST FAILED (an empty home list): the gate printed its OK line and failed after it — `gate_ok` is the choke point, and a green printed beside a red is what a CI reader acts on:\n%s\n' "$out" >&2
      exit 1 ;;
  esac
}

# THE PLANTER CONVENTION, said once for this file: a planter takes its
# own arguments FIRST and the tree LAST, because `gate_selftest_case`
# appends the tree to whatever it was handed. `gate_plant_home_ungated
# PLANT TMP` and `gate_plant_home_gone HOME TMP` are the same shape; a
# planter that needs nothing but the tree takes `TMP` alone.

# The home gone. REMOVED rather than not planted, because the clean
# fixture of a gate that declares a whole-file skip plants every one of
# its homes; that is what makes this a mutation of the clean tree and
# not a fixture written to fail.
gate_plant_home_gone() {
  rm -f "$2/$1"
}

# THE HOME PRESENT AND OUT OF THE SCAN, which is the half `[ -f ]` alone
# cannot see. A `#[cfg(test)] mod NAME;` in the home's own directory's
# `mod.rs` mounts it as a test-only module, so `gate_production_sources`
# drops it from the file set while the file itself stays exactly where
# the skip is anchored — the rustc rule is `lib.sh`'s own §"WHERE A
# TEST-ONLY MODULE LIVES": a `mod.rs` names its SIBLINGS.
#
# THE SAME FIXTURE IS A RED IN ONE KIND OF GATE AND A PASS IN THE OTHER,
# which is why `gate_selftest_homes` takes `--narrowed`. A gate that
# calls `gate_production_sources` no longer reads the home, so its skip
# exempts nothing and it must red; a gate that scans `GATE_SOURCE_FILES`
# whole still reads it, the skip still covers it, and it must not.
#
# A `mod.rs` HOME IS ITS DIRECTORY'S MODULE, so the declaration that
# mounts it names the DIRECTORY and sits ONE LEVEL UP: `mod py;` beside
# `py/`, not `mod mod;` inside it. A declaration resolving onto its own
# declarer names no other file, so the sibling rule applied literally to
# such a home mounts nothing at all.
gate_plant_home_unscanned() {
  local home=$1 tmp=$2
  local base=${home##*/} dir=${home%/*}
  if [ "$base" = mod.rs ]; then
    printf '#[cfg(test)]\nmod %s;\n' "${dir##*/}" > "$tmp/${dir%/*}/mod.rs"
    return
  fi
  printf '#[cfg(test)]\nmod %s;\n' "${base%.rs}" > "$tmp/$dir/mod.rs"
}

# gate_selftest_homes [--narrowed] [--subject S] HOME... — the check's
# cases, for one gate, over the SAME list the gate hands its filter and
# its clean fixture. Each case wants the missing path BY NAME, so a
# diagnosis that named some other home — or named none — fails here
# rather than reading as a pass. `--narrowed` says the gate calls
# `gate_production_sources`, which decides which way the out-of-scan
# case points.
#
# `--subject` BINDS THE HOMES THAT FOLLOW IT to the sentence the gate
# hands `gate_require_homes`, and it is the half a path alone cannot
# check: the refusal prints the subject, so without this a gate that
# attaches one home's subject to another's skip reads as a pass, and
# with it that swap reds here. Repeat the flag to open a new group; the
# homes before any flag are checked by path alone, which is what a
# caller that has not adopted it gets.
#
# ONE RUN PER HOME, rather than one run with the whole list removed: the
# refusal is terminal at the FIRST home it rejects, so a case that
# removed them all would prove only that the first entry is reached.
# That is also the direction with the population — a home is renamed one
# at a time.
gate_selftest_homes() {
  local narrowed=false
  if [ "${1:-}" = --narrowed ]; then narrowed=true; shift; fi
  local home count=0
  local -a also=()
  gate_empty_home_list_case
  while [ $# -gt 0 ]; do
    if [ "$1" = --subject ]; then also=(--also "$2"); shift 2; continue; fi
    home=$1; shift
    count=$((count + 1))
    gate_selftest_case ${also[@]+"${also[@]}"} "$home is not a file under" \
      gate_plant_home_gone "$home"
    if [ "$narrowed" = true ]; then
      gate_selftest_case "$home is in this tree but is not one of the" \
        gate_plant_home_unscanned "$home"
    else
      gate_selftest_passes "a home mounted test-only in a gate that scans every source anyway" \
        gate_plant_home_unscanned "$home"
    fi
  done
  printf '%s selftest OK (the whole-file skip'"'"'s subject): each of the %d home(s) it exempts is a red naming that path — and, where the caller declared one, the subject it exempted — when it leaves the tree, and %s; the clean fixture plants the same list, so a home named in the filter that the fixture does not plant reds the clean case; and `lib.sh`'"'"'s empty-list refusal is terminal through the marker rather than a diagnosis a substitution swallows\n' \
    "$(gate_name)" "$count" \
    "$([ "$narrowed" = true ] \
      && printf 'a red when a cfg(test) mount takes it out of the production set, which is a home this gate no longer reads' \
      || printf 'still exempt when a cfg(test) mount would take it out of a NARROWED set, since this gate scans every source')"
}

# gate_selftest_without_tool TOOL WANT — for a gate that shells out. A
# reader that fails is the SECOND half of S157: the gate dies at the
# assignment that captured it, so what a CI reader sees is whatever the
# tool wrote, with no gate name, no `::error::` framing and no statement
# of what was not decided. TOOL is shadowed by a stub that exits
# non-zero; the gate must fail WITH a diagnosis containing WANT. The stub
# reads its input to the end first: one that quits early can kill the stage
# feeding it, and the gate then names that stage instead.
gate_selftest_without_tool() {
  local tool=$1 want=$2
  local tmp bin out
  tmp=$(mktemp -d); bin=$(mktemp -d)
  gate_plant_clean "$tmp"
  printf '#!/bin/sh\nwhile read -r _; do :; done\nexit 9\n' > "$bin/$tool"
  chmod +x "$bin/$tool"
  if out=$(PATH="$bin:$PATH" "$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1 </dev/null); then
    rm -rf "$tmp" "$bin"
    printf 'SELFTEST FAILED: the gate PASSED with %s failing — a gate that cannot read its subject has not cleared it\n%s\n' "$tool" "$out" >&2
    exit 1
  fi
  rm -rf "$tmp" "$bin"
  gate_selftest_assert_diagnosed "$tool failing" "$out"
  case "$out" in
    *"$want"*) ;;
    *) printf 'SELFTEST FAILED (%s failing): the gate fired with an unexpected message — wanted %s, got:\n%s\n' "$tool" "$want" "$out" >&2
       exit 1 ;;
  esac
}

# gate_selftest_with_broken_tool TOOL WANT SHIM [PLANTER [ARGS...]] —
# gate_selftest_without_tool's TARGETED twin. A stub that fails every
# call proves only that the FIRST matcher cannot die silently; a matcher
# deeper in the gate — one whose status a process substitution swallows,
# say — needs the calls before it to succeed. SHIM is the body of a
# /bin/sh script that shadows TOOL on PATH; it decides per call whether
# to pass through or fail, and reaches the real tool as
# "$GATE_REAL_TOOL". The gate must fail with a gate_error diagnosis
# containing WANT.
#
# THE PLANTER IS OPTIONAL AND IT IS NOT DECORATION. The clean fixture is
# the only tree this helper had, so a failure path a gate reaches ONLY
# on a non-empty or otherwise particular scan was unreachable from any
# self-test — the same gap `gate_selftest_case` closes for matchers, one
# layer down. With a planter the case says the stronger thing: the gate
# fails with the DEAD TOOL's diagnosis and not with the planted breach's,
# because a tool that died could not have seen the breach.
gate_selftest_with_broken_tool() {
  local tool=$1 want=$2 shim=$3
  shift 3
  local tmp bin out real
  real=$(command -v "$tool")
  tmp=$(mktemp -d); bin=$(mktemp -d)
  gate_plant_clean "$tmp"
  # An `if`, not `[ … ] && …`: a false test is a failed statement and
  # errexit would leave this function before it planted anything.
  if [ $# -gt 0 ]; then "$@" "$tmp"; fi
  printf '#!/bin/sh\n%s\n' "$shim" > "$bin/$tool"
  chmod +x "$bin/$tool"
  if out=$(GATE_REAL_TOOL="$real" PATH="$bin:$PATH" "$0" --root "$tmp" ${GATE_SELFTEST_ARGS[@]+"${GATE_SELFTEST_ARGS[@]}"} 2>&1); then
    rm -rf "$tmp" "$bin"
    printf 'SELFTEST FAILED: the gate PASSED with %s broken mid-scan — a matcher that could not run decided nothing, and what it did not match is unknown\n%s\n' "$tool" "$out" >&2
    exit 1
  fi
  rm -rf "$tmp" "$bin"
  gate_selftest_assert_diagnosed "$tool broken mid-scan" "$out"
  case "$out" in
    *"$want"*) ;;
    *) printf 'SELFTEST FAILED (%s broken mid-scan): the gate fired with an unexpected message — wanted %s, got:\n%s\n' "$tool" "$want" "$out" >&2
       exit 1 ;;
  esac
}

# The common tail: --selftest runs both fixtures and exits; otherwise
# the gate runs against GATE_ROOT.
#
# THE `cd` IS CHECKED, and it is the harness's own instance of the class
# this file exists to catch: an unreadable `--root` made `cd` fail under
# errexit and killed the gate at this line, so a reader got bash's
# one-line `cd:` complaint and no gate_error, no gate name, and no
# statement of what was not decided.
gate_main() {
  if [ "$GATE_SELFTEST" = true ]; then
    # NO DEFAULT SELF-TEST. There used to be one — clean fixture plus a
    # single planted violation, parameterised through `gate_main`'s
    # arguments — and every gate in this directory overrode it, while
    # two still passed it arguments naming a planter that call did not
    # run. A default that plants only what the matcher was written for
    # is the shape this whole directory is a reaction to, so a gate with
    # no self-test is a loud failure rather than a quiet minimum.
    if ! declare -F gate_selftest >/dev/null 2>&1; then
      gate_error "$(gate_name): defines no gate_selftest — a guard that has never been shown to fire is not a guard"
      exit 1
    fi
    # A caller's commits name nothing in a planted tree.
    unset GATE_MERGED_MAIN GATE_FORK
    gate_selftest
    exit 0
  fi
  # THE MARKER IS PROVED WRITABLE BEFORE ANYTHING DEPENDS ON IT, and
  # this is the same rule as the two above it: a marker that cannot be
  # created reports nothing, and a `gate_grep` inside a process
  # substitution would then fail exactly the way this file exists to
  # stop — quietly. Creating it also clears a marker left by a crashed
  # earlier run that happened to hold this pid.
  if ! (: > "$GATE_MATCHER_FAILED") 2>/dev/null; then
    gate_error "$(gate_name): cannot create $GATE_MATCHER_FAILED, so a matcher failing mid-scan could not be reported and a green would mean nothing — point TMPDIR at a writable directory"
    exit 1
  fi
  rm -f "$GATE_MATCHER_FAILED"
  if ! cd "$GATE_ROOT" 2>/dev/null; then
    gate_error "$(gate_name): cannot enter --root $GATE_ROOT from $PWD, so the gate scanned nothing — which is not a pass"
    exit 1
  fi
  gate
}
