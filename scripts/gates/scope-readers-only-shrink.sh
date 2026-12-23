#!/usr/bin/env bash
# scope-readers-only-shrink.sh — the records of hand-rolled scope readers
# and of keywords that are no scope question may only shrink against the
# base.
#
# THE RULE. `crates/source-scope` is the one home for scope questions
# about Rust source, and `crates/test-utils/tests/reader_census.rs` keeps
# their ledger. A hand-rolled scope reader that predates the home takes a
# `HandRolled` line only for an item named in
# `HAND_ROLLED_AT_THE_HOMES_ARRIVAL`, the record of such readers as they
# stood when the home landed, keyed `path::item`. A site that spells a
# binding keyword for another reason takes a `NotScope` line only for an
# item named, under that reason, in `NOT_SCOPE_AT_THE_HOMES_ARRIVAL`
# (`Reason path::item`). That file's tests hold each line to its record,
# and make a converted item leave it. Only the base can show that a
# record did not GROW: an entry added in the same change as its reader
# passes every test in the file. This gate compares both records with the
# base, and refuses any entry the base does not hold: a new reader, a new
# reason, a new file for one, or a new item.
#
# THE BASE is lib.sh's ("WHAT A RATCHET COMPARES WITH"). An unscoped CI run
# has none by design (a one-commit checkout, no origin/main): there the gate
# says it compared nothing and passes, as the other only-falls gates do.
#
# WHAT IT CANNOT SEE: a reader the ledger's needle cannot find and no
# review lists (the needle's own doc lists those shapes), and a record
# renamed under another constant (a record's absence is refused, so a
# rename reds here first).
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

LEDGER=crates/test-utils/tests/reader_census.rs
RECORDS="HAND_ROLLED_AT_THE_HOMES_ARRIVAL NOT_SCOPE_AT_THE_HOMES_ARRIVAL"

# The records' entries in FILE, one per line as `NAME entry`; `ABSENT
# NAME` for a record FILE does not hold.
record_of() {
  python3 - "$1" $RECORDS <<'READER'
import re, sys

text = open(sys.argv[1], encoding="utf-8").read()
for name in sys.argv[2:]:
    m = re.search(r"const " + name + r": \[&str; \d+\] = \[(.*?)\];", text, re.S)
    if not m:
        print("ABSENT " + name)
        continue
    body = re.sub(r"//[^\n]*", "", m.group(1))
    for entry in re.findall(r'"([^"]+)"', body):
        print(name + " " + entry.replace("\n", "\\n"))
READER
}

# FILE's entries, each a pin of 1 under its record (`gate_base_pins_compare`),
# less those of the records this change sets.
NEW_HERE=""
entry_counts() {
  local entries name
  entries=$(record_of "$1") || return 1
  for name in $NEW_HERE; do entries=$(grep -v "^$name " <<<"$entries" || true); done
  sed -n '/^ABSENT /d; s/^\([^ ]*\) \(.*\)$/COUNT \1 1 \2/p' <<<"$entries" | sort -u
}

gate() {
  gate_require_file "$LEDGER" "the reader census and its scope ledger"
  local head base absent name raised=$GATE_VIEW_FILE.raised
  if ! head=$(record_of "$LEDGER"); then
    gate_error "the record reader (python3) failed on $LEDGER, so the records were not read: that is not a pass"
    exit 1
  fi
  absent=$(grep '^ABSENT ' <<<"$head" | sed 's/^ABSENT //' || true)
  if [ -n "$absent" ]; then
    gate_error "$LEDGER holds no $absent record: a record of scope readers is gone or renamed, so this gate cannot hold it; restore it, or move this gate with it"
    exit 1
  fi
  if ! gate_base_file "$LEDGER"; then
    gate_ok "the scope-reader records are read (GATE_BASE unset: compared with nothing)"
    return
  fi
  if ! base=$(record_of "$GATE_BASE_FILE"); then
    gate_error "the record reader (python3) failed on the base's $LEDGER, so the records were not compared: that is not a pass"
    exit 1
  fi
  for name in $RECORDS; do
    if grep -qx "ABSENT $name" <<<"$base"; then
      NEW_HERE="$NEW_HERE $name"
    fi
  done
  gate_base_pins_compare "$LEDGER" entry_counts "$raised"
  if [ -s "$raised" ]; then
    sed 's/^RAISED \(.*\): .*$/GREW \1/' "$raised"
    gate_error "a scope-reader record grew (above), and each only shrinks: a new scope reader resolves through \`source_scope::read\`, and a new reason, file or item for a keyword that is no scope question is not recorded here either"
    exit 1
  fi
  if [ -n "$NEW_HERE" ]; then
    gate_ok "the scope-reader records hold no entry above $GATE_BASE_READ (the base holds no${NEW_HERE}: this change sets it)"
  else
    gate_ok "the scope-reader records hold no entry above $GATE_BASE_READ"
  fi
}

# The two records, each from a comma-separated list.
record_text() {
  local name entries e
  for name in $RECORDS; do
    case $name in
      HAND_ROLLED_*) entries=$1 ;;
      *) entries=$2 ;;
    esac
    printf 'const %s: [&str; %s] = [\n' "$name" "$(tr ',' '\n' <<<"$entries" | grep -c .)"
    while IFS= read -r e; do
      [ -n "$e" ] && printf '    "%s",\n' "$e"
    done < <(tr ',' '\n' <<<"$entries")
    printf '];\n'
  done
}

plant_base() {
  git -C "$1" init -q
  git -C "$1" add -A
  git -C "$1" update-ref refs/gate-base "$(git -C "$1" write-tree)"
}

# The clean tree is its own base, so the clean case compares.
gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/test-utils/tests"
  record_text "a.rs::one,b.rs::two" "Message c.rs::m" > "$1/$LEDGER"
  plant_base "$1"
}

plant_grown()        { record_text "a.rs::one,b.rs::two,c.rs::new" "Message c.rs::m" > "$1/$LEDGER"; }
plant_renamed()      { record_text "a.rs::one,b.rs::other" "Message c.rs::m" > "$1/$LEDGER"; }
plant_reason_grown() { record_text "a.rs::one,b.rs::two" "Message c.rs::m,Message d.rs::new" > "$1/$LEDGER"; }
plant_reason_moved() { record_text "a.rs::one,b.rs::two" "Visibility c.rs::m" > "$1/$LEDGER"; }
plant_respaced()     { record_text "a.rs::one,b.rs::two" "Message  c.rs::m" > "$1/$LEDGER"; }
plant_blank()        { record_text "a.rs::one,b.rs::two,  " "Message c.rs::m" > "$1/$LEDGER"; }
plant_shrunk()       { record_text "a.rs::one" "" > "$1/$LEDGER"; }
plant_absent()       { printf '// no record\n' > "$1/$LEDGER"; }
plant_one_absent()   { record_text "a.rs::one" "Message c.rs::m" | sed '/NOT_SCOPE/,$d' > "$1/$LEDGER"; }
plant_new_here() {
  printf '// no record\n' > "$1/$LEDGER"
  plant_base "$1"
  record_text "a.rs::one" "Message c.rs::m" > "$1/$LEDGER"
}
plant_commented_entry() {
  { printf 'const HAND_ROLLED_AT_THE_HOMES_ARRIVAL: [&str; 2] = [\n    "a.rs::one",\n'
    printf '    "b.rs::two", // "c.rs::not_an_entry"\n];\n'
    printf 'const NOT_SCOPE_AT_THE_HOMES_ARRIVAL: [&str; 1] = ["Message c.rs::m"];\n'; } > "$1/$LEDGER"
}
plant_nothing() { :; }
# One more entry in the last record, for an item named SIDE.
add_entry() { sed -i "\$i\\    \"Message new.rs::$2\"," "$1/$LEDGER"; }
# Main lands the ledger; the branch does not.
land_ledger() { [ "$2" = branch ] || record_text "a.rs::one,b.rs::two" "Message c.rs::m" > "$1/$LEDGER"; }
plant_ledger_from_main() {
  rm "$1/$LEDGER"
  gate_plant_main_merge land_ledger "$1"
}

gate_selftest() {
  export GATE_BASE=refs/gate-base
  gate_selftest_clean
  gate_selftest_without_tool python3 "the record reader (python3) failed"
  GATE_BASE="" gate_selftest_passes "no base given (an unscoped run)" plant_nothing
  GATE_BASE=refs/no-such-base gate_selftest_case "is not a commit" plant_nothing
  gate_selftest_case "holds no HAND_ROLLED_AT_THE_HOMES_ARRIVAL" plant_absent
  gate_selftest_case "holds no NOT_SCOPE_AT_THE_HOMES_ARRIVAL" plant_one_absent
  gate_selftest_case --also "GREW HAND_ROLLED_AT_THE_HOMES_ARRIVAL c.rs::new" "only shrinks" plant_grown
  gate_selftest_case --also "GREW HAND_ROLLED_AT_THE_HOMES_ARRIVAL b.rs::other" "only shrinks" plant_renamed
  gate_selftest_case --also "GREW NOT_SCOPE_AT_THE_HOMES_ARRIVAL Message d.rs::new" "only shrinks" plant_reason_grown
  gate_selftest_case --also "GREW NOT_SCOPE_AT_THE_HOMES_ARRIVAL Visibility c.rs::m" "only shrinks" plant_reason_moved
  gate_selftest_case --also "GREW NOT_SCOPE_AT_THE_HOMES_ARRIVAL Message  c.rs::m" "only shrinks" plant_respaced
  gate_selftest_case --also "GREW HAND_ROLLED_AT_THE_HOMES_ARRIVAL   " "only shrinks" plant_blank
  gate_selftest_main_merge add_entry "only shrinks" \
    "GREW NOT_SCOPE_AT_THE_HOMES_ARRIVAL Message new.rs::main" "GREW NOT_SCOPE_AT_THE_HOMES_ARRIVAL Message new.rs::own"
  GATE_BASE=refs/gate-base GATE_MERGED_MAIN=refs/gate-main GATE_FORK=refs/gate-fork \
    gate_selftest_passes "a ledger main landed, merged into a branch that lacks it" plant_ledger_from_main
  gate_selftest_passes "records that shrank" plant_shrunk
  gate_selftest_passes "records the base does not hold yet" plant_new_here
  gate_selftest_passes "an entry named only in a comment" plant_commented_entry
  printf '%s selftest OK: passes a clean tree, no base given, shrunk records, records the base does not hold yet and a commented name; fires on a base it cannot read, a grown or renamed hand-rolled entry, a grown, re-reasoned or respaced NotScope entry, a blank entry and a missing record of either kind, and stays RED when python3 cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
