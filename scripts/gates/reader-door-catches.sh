#!/usr/bin/env bash
# reader-door-catches.sh — every production site that catches an
# undecided outcome and carries on is inside the reader door, ends in a
# refusal, is an assertion's report, or is named beside the row that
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
# THE REGISTER, `reader-door-catches.counts`. Two kinds of line:
#   <shape> <file> <fn> <count> door|refusal|assertion
#   <shape> <file> <fn> <count> row <id>
# names each site of a PINNED shape, keyed by the nearest `fn` above it:
# red on a site the tree has and the register does not, and on one the
# register has and the tree does not. `row <id>` must name a
# `work/**/<id>.md`.
#   logged <file> <count>
# counts the catches of a LOGGED door's outcome per file: red when a
# count rises, and when it falls until the line is lowered.
#   nested <file> <fn> <count> row <id>
# names, by site, the logged catches measured inside the reader door's
# attempts, where an attempt answers past a reading it caught (its
# escalations recorded beside the answer): red when the site's count
# moves either way. Which logged catches run inside an attempt is a
# measurement, not a shape: a new one is seen only as a rise in its
# file's `logged` count.
#
# WHAT IS READ (`reader_door_catches.py`, which states each shape):
# production sources (`crates/*/src`, less test-only mounts and
# `#[cfg(test)]` items), in the code view, outside the funnel's and the
# ladder's homes. Pinned: `unlogged` (a catch of `check_unlogged` or
# `unlogged`), `cast` (`RayFault::InBand` matched, not propagated),
# `unanswered` (the door's `Unanswered` or the side reader's
# `SideUnread` matched, not propagated), `ladder` (a ladder that answers
# past a kept rung), `detached` (a run held as a value, whose caller
# splices it whole, superseded, or not at all). Counted: `logged`.
#
# WHAT IT CANNOT SEE, each a pass where a catch exists:
#   * a catch through any other error type that carries an undecided
#     reading out of a callee (a variant holding an `Indeterminate`),
#     matched and not propagated: the shapes name the funnel's doors,
#     the cast's fault and the door's carrier, not every carrier;
#   * an outcome bound to a name and matched later, or passed to a
#     helper that matches it;
#   * a route taken on a DECIDED reading that differs between a box and
#     its members (a pruning query handing on other candidates, the
#     Boolean's pair walk): no undecided outcome is caught there;
#   * a catch a macro generates;
#   * an arm whose `Err` is propagated by a statement after its first;
#   * an outcome handed straight to a helper (`Reach::of(decide_…(…))`).
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

REGISTER=scripts/gates/reader-door-catches.counts
SCAN="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/reader_door_catches.py"

gate() {
  gate_require_crate_sources
  gate_require_file "$REGISTER" "the reader-door catch register"
  gate_production_sources
  gate_ladder_entry_points
  local -a entries
  mapfile -t entries <<<"$GATE_LADDER_ENTRY_POINTS"
  local hits
  if ! hits=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" | python3 -I "$SCAN" "${entries[@]}"); then
    gate_error "$(gate_name): the catch scanner failed under $PWD — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if ! grep -q '^DONE [0-9]' <<<"$hits"; then
    gate_error "$(gate_name): the catch scanner exited without its DONE line — it did not finish its census, which is not a pass"
    exit 1
  fi
  local report
  report=$(GATE_HITS="$hits" python3 -I - "$REGISTER" <<'PY'
import collections, glob, os, sys
register = sys.argv[1]
live, live_logged, live_site = collections.Counter(), collections.Counter(), collections.Counter()
for line in os.environ["GATE_HITS"].split("\n"):
    p = line.split()
    if p and p[0] == "HIT":
        live[tuple(p[1:4])] += 1
    elif p and p[0] == "LOGGED":
        live_logged[p[1]] += 1
        live_site[("nested",) + tuple(p[1:3])] += 1
rows = {os.path.basename(p)[:-3] for p in glob.glob("work/**/*.md", recursive=True)}
want, want_logged, nested, problems = collections.Counter(), collections.Counter(), collections.Counter(), []
with open(register) as fh:
    for n, raw in enumerate(fh, 1):
        f = raw.split("#", 1)[0].split()
        if not f:
            continue
        if f[0] == "logged" and len(f) == 3 and f[2].isdigit():
            want_logged[f[1]] += int(f[2])
            continue
        ok = len(f) in (5, 6) and f[3].isdigit() and f[0] != "logged"
        if ok and f[0] == "nested":
            ok = len(f) == 6 and f[4] == "row" and f[5] in rows
            if ok:
                nested[tuple(f[:3])] += int(f[3])
                continue
        if ok and len(f) == 5:
            ok = f[4] in ("door", "refusal", "assertion")
        elif ok:
            ok = f[4] == "row"
            if ok and f[5] not in rows:
                problems.append(f"{register}:{n}: row `{f[5]}` names no work/**/{f[5]}.md")
        if not ok:
            problems.append(f"{register}:{n}: want `<shape> <file> <fn> <count> door|refusal|assertion|row <id>` or `logged <file> <count>`: {raw.strip()}")
            continue
        want[tuple(f[:3])] += int(f[3])
for key in sorted(set(live) | set(want)):
    if live[key] != want[key]:
        problems.append(f"{' '.join(key)}: {live[key]} in the tree, {want[key]} registered")
for key in sorted(nested):
    if live_site[key] != nested[key]:
        problems.append(f"{' '.join(key)}: {live_site[key]} in the tree, {nested[key]} registered")
for key in sorted(set(live_logged) | set(want_logged)):
    if live_logged[key] != want_logged[key]:
        problems.append(f"logged {key}: {live_logged[key]} in the tree, {want_logged[key]} registered")
print("\n".join(problems))
PY
)
  if [ -n "$report" ]; then
    printf '%s\n' "$report"
    gate_error "catches of an undecided outcome differ from $REGISTER (above): try readings in turn through geom_core::k_stats::read_in_turn, or register the site with the row that holds it"
    exit 1
  fi
  gate_ok "every production catch of an undecided outcome is in the reader door, ends in a refusal, or is registered with its row"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom-core/src" "$1/scripts/gates" "$1/work/p"
  printf 'pub fn climb<I>(answering: Answering, rungs: I) {}\n' > "$1/crates/geom-core/src/ladder.rs"
  printf '# none\n' > "$1/$REGISTER"
  printf -- '---\nid: carrier\n---\n' > "$1/work/p/carrier.md"
}

plant_unlogged_catch() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn reader(b: Band) -> bool {\n    matches!(k_stats::check_unlogged("n", 1.0, b, "F0"), Ok(Sign::Positive))\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_unlogged_registered() {
  plant_unlogged_catch "$1"
  printf 'unlogged crates/planted/src/lib.rs reader 1 row carrier\n' >> "$1/$REGISTER"
}

plant_unlogged_propagated() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn reader(b: Band) -> Result<bool, E> {\n    match k_stats::check_unlogged("n", 1.0, b, "F0") {\n        Ok(s) => Ok(s == Sign::Positive),\n        Err(e) => Err(e.into()),\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_cast_caught() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn rays(r: Result<u8, RayFault<E>>) -> Option<u8> {\n    match r {\n        Ok(v) => Some(v),\n        Err(RayFault::InBand(_)) => None,\n        Err(_) => None,\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_unanswered_carried_on() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn side(r: Result<Sign, Unanswered<u8>>) -> Sign {\n    match r {\n        Ok(s) => s,\n        Err(Unanswered::Unread { .. }) => Sign::Zero,\n        Err(e) => panic!(),\n    }\n}\n' \
    > "$1/crates/planted/src/lib.rs"
}

plant_ladder() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn search() { climb(Answering::Any, xs, f); }\n' > "$1/crates/planted/src/lib.rs"
}

plant_detached_dropped() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn quiet() -> u8 { let (v, _) = k_stats::detached(|| 1); v }\n' > "$1/crates/planted/src/lib.rs"
}

plant_logged_catch() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn reader(b: Band) -> bool {\n    decide("n", m, b).is_ok()\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_logged_counted() {
  plant_logged_catch "$1"
  printf 'logged crates/planted/src/lib.rs 1\n' >> "$1/$REGISTER"
}

plant_nested_moved() {
  plant_logged_catch "$1"
  printf 'logged crates/planted/src/lib.rs 1\nnested crates/planted/src/lib.rs reader 2 row carrier\n' >> "$1/$REGISTER"
}

plant_nested_pinned() {
  plant_logged_catch "$1"
  printf 'logged crates/planted/src/lib.rs 1\nnested crates/planted/src/lib.rs reader 1 row carrier\n' >> "$1/$REGISTER"
}

plant_compared_catch() {
  mkdir -p "$1/crates/planted/src"
  printf 'pub fn reader(b: Band) -> bool {\n    decide("n", m, b) == Ok(Sign::Positive)\n}\n' > "$1/crates/planted/src/lib.rs"
}

plant_row_gone() {
  plant_unlogged_catch "$1"
  printf 'unlogged crates/planted/src/lib.rs reader 1 row no-such-row\n' >> "$1/$REGISTER"
}

plant_stale_entry() {
  printf 'cast crates/clean/src/lib.rs rays 1 refusal\n' >> "$1/$REGISTER"
}

plant_in_a_test_module() {
  mkdir -p "$1/crates/planted/src"
  printf '#[cfg(test)]\nmod rows {\n    fn reader(b: Band) -> bool {\n        decide("n", m, b).is_ok()\n    }\n}\n' > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="catches of an undecided outcome differ"
  gate_selftest_clean
  gate_selftest_without_tool python3 "the catch scanner failed"
  gate_selftest_case "$want" plant_unlogged_catch
  gate_selftest_case "$want" plant_cast_caught
  gate_selftest_case "$want" plant_unanswered_carried_on
  gate_selftest_case "$want" plant_ladder
  gate_selftest_case "$want" plant_detached_dropped
  gate_selftest_case "$want" plant_logged_catch
  gate_selftest_case "$want" plant_compared_catch
  gate_selftest_case "$want" plant_nested_moved
  gate_selftest_case "$want" plant_row_gone
  gate_selftest_case "$want" plant_stale_entry
  gate_selftest_passes "a registered unlogged catch" plant_unlogged_registered
  gate_selftest_passes "a propagated unlogged outcome" plant_unlogged_propagated
  gate_selftest_passes "a counted logged catch" plant_logged_counted
  gate_selftest_passes "a pinned nested site" plant_nested_pinned
  gate_selftest_passes "a catch inside a #[cfg(test)] module" plant_in_a_test_module
  printf '%s selftest OK: passes a clean tree, a registered and a propagated unlogged outcome, a counted logged catch, a pinned nested site and one in a test module; fires on an unregistered unlogged, cast, unanswered, ladder, detached, logged and compared catch, on a nested site whose count moved, on a row that names no work item and on a stale entry, and stays RED when python3 cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
