#!/usr/bin/env bash
# reader-door-catches.sh — every production site that catches an
# undecided outcome and carries on is inside the reader door, ends in a
# refusal, is an assertion's report, or is marked with the row that
# holds it. ONE home; ci.yml's `lint` job runs every gate in this
# directory.
#
# THE RULE (docs/ERROR-DESIGN.md E6). A reader that tries sufficient
# readings in turn owns its attempts: an attempt, abandoned or
# answering, leaves no step and no escalation on the node, and the
# reader records its answer once. `geom_core::k_stats::read_in_turn` is
# the one place code may catch an undecided reading and try another. A
# catch anywhere else either puts its route on a node's record (the
# leaf parts from its witness with no decision turned) or leaves an
# escalation where the question was answered (the leaf bisects where it
# could certify).
#
# THREE HOLDS, none a copy of the tree (scripts/gates/README.md, "What a
# census compares the tree against"):
#
# 1. NAMED ITEMS, clippy's. `geom_core::k_stats::check_unlogged`,
#    `unlogged`, `unlogged_but_escalations`, `detached`, `map_detached` and `sealed` are in `clippy.toml`'s
#    `disallowed-methods`: each production call is allowed where it
#    stands, `#[expect(clippy::disallowed_methods, reason = "reader
#    door, <class>: <why>")]` on its `fn`, whatever form its outcome is
#    caught in (`clippy.toml` names the classes). A plain clippy run
#    resolves the path, aliases included, and reds a stale expectation;
#    CI's clippy force-warns the lint (another census reads every use),
#    so there a new call is no error and only THIS gate reds: it holds
#    that each call's innermost enclosing `fn` carries the reason
#    (`UNREASONED`), reading the attributes above it. It sees a call by
#    the item's own name, the item taken as a value, and an alias's
#    `use … as` (red where written: call the item by its name); a call
#    through an alias it does not see. A reason is per `fn`: a later
#    call added to a reasoned `fn` rides the old reason, which is the
#    reviewer's to read. `profile`'s crate-local `gate::check_unlogged`
#    is held the same way. A `detached` run whose recording is let go in
#    the statement that takes it (`LETGO`: `let (x, _) = detached(…)`,
#    `detached(…).0`) is red whatever its reason: `k_stats::Sealed::dropped_under`
#    drops one under the ledger row that argues it. Not seen: a pair bound
#    whole whose recording is never read, or read on one branch only.
#
# 2. HAZARD SITES, this gate's: a pattern naming `RayFault::InBand`
#    (`cast`), or `Unanswered::`, `SideUnread::InBand` or
#    `SideUnread::Fallback` (`unanswered`), whose arm does not propagate
#    an `Err`, and an `Unanswered`'s attempts read (`.into_attempts()`).
#    Each carries its decision where it is written:
#        // reader_door: CLASS — WHY
#    on its line or above it in the same statement (`site_markers.py`'s
#    walk). CLASS is `door` (an attempt's ending inside the reader door),
#    `refusal` (the catch hands on no answer: it ends in a refusal),
#    `assertion` (a check that decides nothing a build reads), or the id
#    of an open `work/` row that holds a reader of the door's kind
#    outside it. Red on an unmarked site, an unknown class, a malformed
#    marker, and a marker no site's walk meets.
#
# 3. A DEBT, counted against the base: each catch of a LOGGED
#    door's outcome (`decide` and its kin) not propagated
#    (`work/attempts/a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered.md`).
#    The same counter runs on the base's tree (`GATE_BASE`) and this
#    one's; red when a file's count rises (`census_ratchet.py`: a moved
#    file keeps its count). A fall edits nothing. A logged catch may
#    carry a marker too, as the ones measured inside the reader door's
#    attempts do (the row that holds them as their CLASS); a marker on
#    one is held to the grammar and the classes above, and is never
#    required.
#
# WHAT IS READ (`reader_door_catches.py`, which states each shape):
# production sources (`crates/*/src`, less test-only mounts and
# `#[cfg(test)]` items), in the code view, outside the funnel's and the
# ladder's homes. Ladders that answer past a kept rung are
# `any-climb-pins`'.
#
# WHAT IT CANNOT SEE, each a pass where a catch exists:
#   * a catch through any other error type that carries an undecided
#     reading out of a callee (a variant holding an `Indeterminate`),
#     matched and not propagated: the shapes name the funnel's doors,
#     the cast's fault and the door's carrier, not every carrier;
#   * an outcome bound to a name and matched later, or passed to a
#     helper that matches it, or handed straight to a helper
#     (`Reach::of(decide_…(…))`) other than `Result`'s own
#     (`Result::ok(decide(…))` is read);
#   * an `Err` arm guarded by a test of the error
#     (`Err(e) if e.in_band() => …`) is read as any `Err` arm is: by
#     whether its body propagates, not by its guard; on a ray's fault a
#     guard that tests for in-band (`Err(e) if e.in_band()`) names no
#     `RayFault::InBand` and is not a cast site;
#   * an outcome handed out of a closure and caught there
#     (`(|| decide(..))().ok()`);
#   * an `Unanswered` or `SideUnread` carried on by a combinator over its
#     `Result` (`.unwrap_or(..)`, `.ok()`): the type is not in the text;
#   * a route taken on a DECIDED reading that differs between a box and
#     its members (a pruning query handing on other candidates, the
#     Boolean's pair walk): no undecided outcome is caught there;
#   * a catch a macro generates;
#   * an arm whose `Err` is propagated by a statement after its first;
#   * WHICH logged catches run inside an attempt: a measurement, not a
#     shape. The measured ones carry their marker; a new one is seen
#     only as a rise in its file's count.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

SCAN="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/reader_door_catches.py"
MARKERS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/site_markers.py"

census_of_tree() {
  gate_require_crate_sources
  gate_production_sources
  gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" | python3 -I "$SCAN"
}

gate() {
  local now=$GATE_VIEW_FILE.census-now raised=$GATE_VIEW_FILE.raised
  local base_note="no base given (GATE_BASE unset), so no logged count was compared with one"
  local based=false
  gate_base_census_start 'crates/*/src/**' && based=true
  if ! census_of_tree > "$now"; then
    gate_error "$(gate_name): the catch scanner failed under $PWD — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if ! grep -q '^DONE [0-9]' "$now"; then
    gate_error "$(gate_name): the catch scanner exited without its DONE line — it did not finish its census, which is not a pass"
    exit 1
  fi
  local failed=0
  : > "$raised"
  if [ "$based" = true ]; then
    gate_base_census_compare "$now" "$raised" crates
    base_note="no file's logged count above $GATE_BASE_READ"
  fi
  if [ -s "$raised" ]; then
    cat "$raised"
    gate_error "a file catches a logged door's undecided outcome more often than before this change (above): try readings in turn through geom_core::k_stats::read_in_turn, or propagate the refusal. A file moved by git keeps its base count; a file split from another names it (\`// census-origin: OLD_PATH\`)"
    failed=1
  fi
  # The sites, for the marker walk: file, line, word, ordinal, shape, text.
  local sites=$GATE_VIEW_FILE.sites lines=$GATE_VIEW_FILE.lines files=$GATE_VIEW_FILE.files
  gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" > "$lines"
  printf '%s\n' "${GATE_PRODUCTION_FILES[@]}" > "$files"
  if ! python3 -I - "$now" "$lines" > "$sites" <<'PY'
import sys
with open(sys.argv[1], encoding="utf-8") as fh:
    sites = [p for p in map(str.split, fh) if len(p) == 5 and p[0] == "SITE"]
wanted = {f"{path}:{line}" for _, _, path, line, _ in sites}
code = {}
with open(sys.argv[2], encoding="utf-8") as fh:
    for rec in fh:
        p = rec.rstrip("\n").split(":", 2)
        if len(p) == 3 and f"{p[0]}:{p[1]}" in wanted:
            code[f"{p[0]}:{p[1]}"] = p[2]
for _, shape, path, line, word in sites:
    print("\t".join([path, line, word, "1", shape, code.get(f"{path}:{line}", "")]))
PY
  then
    gate_error "$(gate_name): the site list could not be written — the markers were not read, which is not a pass"
    exit 1
  fi
  local marked
  if ! marked=$(python3 -I "$MARKERS" reader_door "$sites" "$lines" "$files"); then
    gate_error "$(gate_name): site_markers.py failed — the markers were not read, which is not a pass"
    exit 1
  fi
  local problems
  problems=$(MARKED="$marked" NOW="$now" python3 -I - <<'PY'
import glob, os, re
FN = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s")
with open(os.environ["NOW"], encoding="utf-8") as fh:
    for rec in fh:
        p = rec.split()
        if len(p) == 4 and p[0] == "LETGO":
            print(f"LETGO {p[1]}:{p[2]}: a held run's recording is let go where it is taken: drop it through k_stats::sealed(..).dropped_under(\"F..\"), under the ledger row that argues it")
        if len(p) != 4 or p[0] != "NAMED":
            continue
        path, line, item = p[1], int(p[2]), p[3]
        with open(path, encoding="utf-8") as src:
            lines = src.read().split("\n")
        # The innermost fn whose body holds the call: a nested item
        # declared above the call inside the same body is skipped by
        # counting braces from each candidate to the call.
        def encloses(k):
            depth, opened = 0, False
            for t in lines[k:line]:
                t = re.sub(r'//.*|"(?:\\.|[^"\\])*"', "", t)
                for c in t:
                    if c == "{":
                        depth, opened = depth + 1, True
                    elif c == "}":
                        depth -= 1
                        if opened and depth == 0:
                            return False
            return opened and depth > 0
        k = line - 1
        while k >= 0 and not (FN.match(lines[k]) and encloses(k)):
            k -= 1
        attrs, j = [], k - 1
        while j >= 0:
            t = lines[j].strip()
            if not t or t.endswith(("}", ";")) and not t.startswith(("#[", ")]")):
                break
            attrs.append(t)
            j -= 1
        block = " ".join(attrs)
        if k < 0 or "clippy::disallowed_methods" not in block or 'reason = "reader door' not in block:
            print(f"UNREASONED {path}:{line}: `{item}` in a fn with no #[expect(clippy::disallowed_methods, reason = \"reader door, <class>: <why>\")]")
rows = {}
for p in glob.glob("work/**/*.md", recursive=True):
    with open(p, encoding="utf-8") as fh:
        head = fh.read(2000)
    m = re.search(r"^status:\s*(\S+)", head, re.M)
    rows[os.path.basename(p)[:-3]] = m.group(1) if m else None
fixed = {"door", "refusal", "assertion"}
for line in os.environ["MARKED"].split("\n"):
    if not line:
        continue
    if line.startswith(("STALE ", "MALFORMED ")):
        print(line)
        continue
    path, shape, at, cls, why = line.split("\t")
    if cls == "-":
        if shape != "logged":
            print(f"UNMARKED {at}: a `{shape}` site with no `// reader_door: CLASS — WHY` marker")
        continue
    if not why.strip():
        print(f"CLASS {at}: `{cls}` with no reason")
    elif cls not in fixed and rows.get(cls, "closed") in (None, "closed"):
        print(f"CLASS {at}: `{cls}` is neither door, refusal nor assertion, nor an open work/ row")
PY
)
  if [ -n "$problems" ]; then
    printf '%s\n' "$problems"
    gate_error "a reader-door site's marker is missing, stale, malformed or of an unknown class, or a named item's call carries no reason (above): a site carries '// reader_door: CLASS — WHY' on its line or above it in the same statement, CLASS door, refusal, assertion or an open work/ row's id; a call of check_unlogged, unlogged, unlogged_but_escalations, detached, map_detached or sealed sits in a fn carrying #[expect(clippy::disallowed_methods, reason = \"reader door, <class>: <why>\")]; or try the readings in turn through geom_core::k_stats::read_in_turn, or read a search's one-sided test through geom_core::k_stats::one_sided"
    failed=1
  fi
  [ "$failed" -eq 0 ] || exit 1
  gate_ok "every production catch of a cast or an unanswered question carries its decision, every call of a named item its reason, and $base_note"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/work/p"
  printf -- '---\nid: carrier\nstatus: open\n---\n' > "$1/work/p/carrier.md"
}

plant_cast_caught() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn rays(r: Result<u8, RayFault<E>>) -> Option<u8> {\n    match r {\n        Ok(v) => Some(v),\n        Err(RayFault::InBand(_)) => None,\n        Err(_) => None,\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_cast_marked() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn rays(r: Result<u8, RayFault<E>>) -> Option<u8> {\n    match r {\n        Ok(v) => Some(v),\n        // reader_door: carrier — the row holds it\n        Err(RayFault::InBand(_)) => None,\n        Err(_) => None,\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_cast_unknown_class() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn rays(r: Result<u8, RayFault<E>>) -> Option<u8> {\n    match r {\n        Ok(v) => Some(v),\n        // reader_door: no-such-row — nothing holds it\n        Err(RayFault::InBand(_)) => None,\n        Err(_) => None,\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_stale_marker() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn rays() -> u8 {\n    // reader_door: refusal — once a cast\n    1\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_unanswered_carried_on() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn side(r: Result<Sign, Unanswered<u8>>) -> Sign {\n    match r {\n        Ok(s) => s,\n        Err(Unanswered::Unrecorded { .. }) => Sign::Zero,\n        Err(e) => panic!(),\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

# The side reader's own carrier, alone in its file.
plant_side_unread_carried_on() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn side(r: Result<Sign, E>) -> Sign {\n    match r {\n        Ok(s) => s,\n        Err(SideUnread::Fallback) => Sign::Zero,\n        Err(e) => panic!(),\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_attempts_read() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn side(u: Unanswered<u8>) -> usize {\n    u.into_attempts().len()\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_logged_marked() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn reader(b: Band) -> bool {\n    // reader_door: carrier — measured inside an attempt\n    decide("n", m, b).is_ok()\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_logged_unmarked() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn reader(b: Band) -> bool {\n    decide("n", m, b).is_ok()\n}\n' > "$1/crates/planted/src/lib.rs"
}

append_logged() {
  printf 'pub fn reader(b: Band) -> bool {\n    decide("n", m, b).is_ok()\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_detached_unreasoned() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn quiet() -> u8 {\n    let (v, _) = k_stats::detached(|| 1);\n    v\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_detached_reasoned() {
  mkdir -p "$1/crates/planted/src"
  printf '#[expect(\n    clippy::disallowed_methods,\n    reason = "reader door, whole: a planted reading"\n)]\npub fn quiet() -> u8 {\n    let (v, log) = k_stats::detached(|| 1);\n    k_stats::splice(log);\n    v\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_detached_let_go() {
  mkdir -p "$1/crates/planted/src"
  printf '#[expect(\n    clippy::disallowed_methods,\n    reason = "reader door, dropped: a planted reading"\n)]\npub fn quiet() -> u8 {\n    let (v, _log) = k_stats::detached(|| 1);\n    v\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_detached_first_half() {
  mkdir -p "$1/crates/planted/src"
  printf '#[expect(\n    clippy::disallowed_methods,\n    reason = "reader door, dropped: a planted reading"\n)]\npub fn quiet() -> u8 {\n    k_stats::detached(|| (1, 2).1)\n        .0\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_detached_aliased() {
  mkdir -p "$1/crates/planted/src"
  printf 'use geom_core::k_stats::detached as held_run;\npub fn quiet() -> u8 { 1 }\n' > "$1/crates/planted/src/lib.rs"
}

plant_detached_as_a_value() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn quiet() -> u8 {\n    let f = k_stats::unlogged::<u8>;\n    1\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows {\n    fn rays(r: Result<u8, RayFault<E>>) -> Option<u8> {\n        match r {\n            Ok(v) => Some(v),\n            Err(RayFault::InBand(_)) => None,\n            Err(_) => None,\n        }\n    }\n}\n' > "$1/crates/planted/src/lib.rs"
}

# THE SCANNER'S FORMS, each a catch of a logged door's outcome the
# counter must count (the forms two reviews planted). Run straight
# through the scanner: the delta needs a base, which a
# planted tree has none of.
scanner_counts() {
  local form=$1 out
  out=$(printf 'crates/p/src/lib.rs:1:pub fn reader(b: Band) -> u8 {\ncrates/p/src/lib.rs:2:    %s\ncrates/p/src/lib.rs:3:}\n' "$form" \
    | python3 -I "$SCAN") || { printf 'SELFTEST FAILED: the scanner failed on %s\n' "$form" >&2; exit 1; }
  if ! grep -q '^COUNT logged 1 crates/p/src/lib.rs$' <<<"$out"; then
    printf 'SELFTEST FAILED: the scanner does not count the catch in `%s`:\n%s\n' "$form" "$out" >&2
    exit 1
  fi
}

# Each named item's call, alone in its file, is named.
scanner_names() {
  local item=$1 out
  out=$(printf 'crates/p/src/lib.rs:1:pub fn quiet() -> u8 { %s(|| 1) }\n' "$item" | python3 -I "$SCAN") \
    || { printf 'SELFTEST FAILED: the scanner failed on a call of %s\n' "$item" >&2; exit 1; }
  if ! grep -qx "NAMED crates/p/src/lib.rs 1 $item" <<<"$out"; then
    printf 'SELFTEST FAILED: the scanner does not name the call of `%s`:\n%s\n' "$item" "$out" >&2
    exit 1
  fi
}

scanner_passes() {
  local form=$1 out
  out=$(printf 'crates/p/src/lib.rs:1:pub fn reader(b: Band) -> Result<u8, E> {\ncrates/p/src/lib.rs:2:    %s\ncrates/p/src/lib.rs:3:}\n' "$form" \
    | python3 -I "$SCAN") || { printf 'SELFTEST FAILED: the scanner failed on %s\n' "$form" >&2; exit 1; }
  if grep -q '^COUNT logged' <<<"$out"; then
    printf 'SELFTEST FAILED: the scanner counts a propagated outcome in `%s`:\n%s\n' "$form" "$out" >&2
    exit 1
  fi
}

gate_selftest() {
  # The planted trees have no history: a caller's GATE_BASE (run-gates.sh
  # sets it locally) names no commit there.
  unset GATE_BASE
  local want="marker is missing, stale, malformed or of an unknown class"
  gate_selftest_clean
  gate_selftest_without_tool python3 "the catch scanner failed"
  gate_selftest_case "$want" plant_cast_caught
  gate_selftest_case "$want" plant_cast_unknown_class
  gate_selftest_case "$want" plant_stale_marker
  gate_selftest_case "$want" plant_unanswered_carried_on
  gate_selftest_case --also "UNMARKED crates/planted/src/lib.rs:4: a \`unanswered\` site" "$want" plant_side_unread_carried_on
  gate_selftest_case "$want" plant_attempts_read
  gate_selftest_case "$want" plant_detached_unreasoned
  gate_selftest_case "$want" plant_detached_aliased
  gate_selftest_case "$want" plant_detached_as_a_value
  gate_selftest_case --also "LETGO crates/planted/src/lib.rs:6" "$want" plant_detached_let_go
  gate_selftest_case --also "LETGO crates/planted/src/lib.rs:6" "$want" plant_detached_first_half
  gate_selftest_passes "a held run whose fn carries its reason" plant_detached_reasoned
  gate_selftest_passes "a marked cast" plant_cast_marked
  gate_selftest_passes "a logged catch, marked" plant_logged_marked
  gate_selftest_passes "a logged catch, unmarked (a debt held by the base's count)" plant_logged_unmarked
  gate_selftest_passes "a cast inside a #[cfg(test)] module" plant_in_a_test_module
  gate_selftest_main_merge append_logged "more often than before this change" \
    "RAISED logged crates/clean/src/lib.rs: 1 -> 3" "RAISED logged crates/clean/src/lib.rs: 3 -> 4"
  local item
  for item in check_unlogged unlogged_but_escalations unlogged detached map_detached sealed; do
    scanner_names "$item"
  done
  scanner_counts 'decide("n", m, b).is_ok()'
  scanner_counts 'decide("n", m, b) == Ok(Sign::Positive)'
  scanner_counts 'matches!(decide_apart("n", m, b), Ok(Apart::Shown(_)))'
  scanner_counts 'if let Err(_) = decide("n", m, b) { return 1; }'
  scanner_counts 'let Err(e) = decide("n", m, b) else { return 1; };'
  scanner_counts 'decide("n", m, b).map(|s| s.flip()).ok()'
  scanner_counts 'decide("n", m, b).map_err(push).ok()'
  scanner_counts 'decide("n", m, b).and_then(|s| other(s)).is_ok()'
  scanner_counts 'Result::ok(decide("n", m, b))'
  scanner_counts 'match decide("n", m, b) { Ok(s) => 1, other => 0 }'
  scanner_counts 'decide("n", m, b).as_ref().ok()'
  scanner_counts 'decide("n", m, b).into_iter().next()'
  scanner_counts 'match decide("n", m, b) { Ok(s) => 1, Err(e) if e.terminal_sliver => 0, Err(e) => return 2 }'
  scanner_passes 'match decide("n", m, b) { Ok(s) => Ok(1), Err(e) => Err(e.into()) }'
  scanner_passes 'decide("n", m, b).map(|s| 1).map_err(E::from)'
  printf '%s selftest OK: passes a clean tree, a marked cast, a logged catch marked or not, and a cast in a test module; fires on an unmarked cast, an unknown class, a stale marker, an unanswered question carried on (each carrier alone in its file) and its attempts read, an unreasoned held run, an alias of one, one taken as a value and one whose recording is let go, and stays RED when python3 cannot run; passes a reasoned one; the scanner names a call of each of the six items, and counts thirteen forms of a logged catch and none of a propagated outcome\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
