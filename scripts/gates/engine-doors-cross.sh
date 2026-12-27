#!/usr/bin/env bash
# engine-doors-cross.sh — neither engine of topo names a door of the other,
# and no engine declares a crate-visible item (`crates/topo/README.md`,
# `[topo.homes]`).
#
# WHY. An engine's insides are `pub(in crate::<engine>)`, so the compiler
# refuses an outside name of one. It allows two things that the clause does
# not: a door (`pub`, re-exported by `lib.rs`) named inside the other
# engine, and a `pub(crate)` item, which reads as an engine's inside and is
# the whole crate's. What both engines need belongs at the crate root.
#
# WHAT IT READS: the doors, from `lib.rs`'s `pub use boolean::…;` and
# `pub use splitting::…;`, so no list is kept here; then every file of the
# two engines, test modules included, for a path through the crate root to
# a door of the other engine or to the other engine itself, for a glob of
# the crate root, and for `pub(crate)`, or `pub(super)` where `super` is the
# root.
#
# WHAT IT CANNOT SEE:
#   * a door reached by a `super::` path that climbs to the root without
#     naming the engine (`super::super::union`);
#   * a door's name brought in by a `use … as` of a third module.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

TOPO=crates/topo/src

# Reads the code view (`path:line:text`) on stdin; prints the count of doors
# read, then each finding.
# shellcheck disable=SC2016
CROSSINGS='
import collections, re, sys
ENGINES = ("boolean", "splitting")
root = sys.argv[1]
code = collections.OrderedDict()
for record in sys.stdin:
    path, line, text = record.rstrip("\n").split(":", 2)
    code.setdefault(path, []).append((int(line), text))
def names(tail):
    tail = re.sub(r"\w+\s+as\s+(\w+)", r"\1", tail)
    return set(re.findall(r"\b\w+\b(?!\s*::)", tail))
def joined(lines):
    starts, at = [], 0
    for number, t in lines:
        starts.append((at, number)); at += len(t) + 1
    return "\n".join(t for _, t in lines), starts
lib, _ = joined(code.get(root + "/lib.rs", []))
doors = {e: set() for e in ENGINES}
for m in re.finditer(r"\bpub\s+use\s+(?:crate\s*::\s*)?(boolean|splitting)\s*::([^;]*);", lib):
    doors[m.group(1)] |= names(m.group(2))
print(*(len(doors[e]) for e in ENGINES))
def in_a_module(text, at):
    held = []
    for m in re.finditer(r"\bmod\s+\w+\s*\{|[{}]", text[:at]):
        if m.group() == "}":
            held and held.pop()
        else:
            held.append(m.group() != "{")
    return any(held)
for path, lines in code.items():
    if not path.startswith(root + "/"):
        continue
    rest = path[len(root) + 1:]
    engine = re.split(r"[/.]", rest)[0]
    if engine not in ENGINES:
        continue
    other = ENGINES[1 - ENGINES.index(engine)]
    text, starts = joined(lines)
    def say(at, what):
        print(f"{path}:{max(n for s, n in starts if s <= at)}: {what}")
    for m in re.finditer(r"(?<![\w:])crate\s*::\s*(\w+|\*|\{[^;]*?\}(?=\s*;))", text):
        first = m.group(1)
        if first.startswith("{"):
            depth, flat = 0, ""
            for c in first[1:-1]:
                depth += (c == "{") - (c == "}")
                flat += c if depth == 0 else " "
            parts = [p.split("::")[0].split(" as ")[0].strip() for p in flat.split(",")]
        else:
            parts = [first]
        for name in parts:
            if name == "*":
                say(m.start(), "a glob of the crate root, whose names no reader can tell")
            elif name == other or name in doors[other]:
                say(m.start(), f"names {other}: {name}")
    for m in re.finditer(r"\bsuper\s*::\s*" + other + r"\b", text):
        say(m.start(), f"names {other}: {other}")
    for m in re.finditer(r"\bpub\s*\(\s*(?:in\s+)?crate\s*\)", text):
        say(m.start(), "declares a crate-visible item")
    if rest in (engine + "/mod.rs", engine + ".rs"):
        for m in re.finditer(r"\bpub\s*\(\s*super\s*\)", text):
            if not in_a_module(text, m.start()):
                say(m.start(), "declares a crate-visible item")
'

gate() {
  gate_require_crate_sources
  gate_require_file "$TOPO/lib.rs" "the engines' doors are read from its re-exports"
  local files=() out boolean splitting found
  mapfile -t files < <(printf '%s\n' "${GATE_SOURCE_FILES[@]}" |
    grep -E "^(\./)?$TOPO/(lib\.rs|(boolean|splitting)(/.*)?(\.rs)?)$" || true)
  GATE_SCAN_FILES=${#files[@]}
  if ! out=$(gate_rust_code "${files[@]}" | sed 's|^\./||' | python3 -c "$CROSSINGS" "$TOPO"); then
    gate_error "the reader failed under $PWD (its own message is above, if it had one), so no path was read, which is not a pass"
    exit 1
  fi
  read -r boolean splitting <<< "${out%%$'\n'*}"
  if [ "$boolean" -eq 0 ] || [ "$splitting" -eq 0 ]; then
    gate_error "$TOPO/lib.rs re-exports no door of an engine that this gate can read (boolean $boolean, splitting $splitting): no name was compared, which is not a pass"
    exit 1
  fi
  found=$(printf '%s\n' "$out" | tail -n +2)
  if [ -n "$found" ]; then
    printf '%s\n' "$found"
    gate_error "an engine names a door of the other, or shows an item to the whole crate (above): what is needed outside an engine belongs at topo's crate root (crates/topo/README.md, [topo.homes])"
    exit 1
  fi
  gate_ok "neither engine names a door of the other ($boolean of the Boolean's and $splitting of the split's read), and neither shows an item to the whole crate"
}

append() {
  mkdir -p "$(dirname "$1/$TOPO/$3")"
  printf '%s\n' "$2" >> "$1/$TOPO/$3"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  append "$1" 'pub mod boolean; pub mod splitting; pub mod shared;
pub use boolean::{Op, zip::{join, held as kept}};
pub use splitting::cut;' lib.rs
  append "$1" 'pub fn join() { crate::shared::read(); let _ = crate::Op::A; }
pub(in crate::boolean) fn inside() {}
mod zip { pub(super) fn held() {} }' boolean/mod.rs
  append "$1" 'pub fn cut() { crate::shared::read(); let cut = crate::cut; } // crate::join' splitting/mod.rs
}

plant_door()        { append "$1" 'fn a() { crate::join(); }' splitting/mod.rs; }
plant_renamed()     { append "$1" 'fn a() { crate::kept(); }' splitting/finish.rs; }
plant_group()       { append "$1" 'use crate::{shared::{read, more},
    cut};' boolean/zip.rs; }
plant_engine()      { append "$1" 'use crate::splitting::cut;' boolean/zip.rs; }
plant_super()       { append "$1" 'use super::super::boolean::join;' splitting/finish.rs; }
plant_test()        { append "$1" '#[cfg(test)] mod rows { fn a() { crate::Op::A; } }' splitting/finish.rs; }
plant_glob()        { append "$1" 'use crate::*;' splitting/finish.rs; }
plant_crate()       { append "$1" 'pub(crate) fn leak() {}' boolean/zip.rs; }
plant_super_root()  { append "$1" 'impl S { pub(super) fn leak() {} }' splitting/mod.rs; }
plant_no_doors()    { sed -i '/^pub use splitting/d' "$1/$TOPO/lib.rs"; }
plant_root_reads()  { append "$1" 'fn a() { crate::join(); crate::cut(); } pub(crate) fn b() {}' shared.rs; }
plant_a_field()     { append "$1" 'fn a(x: X) { x.join; other::join(); }' splitting/finish.rs; }

gate_selftest() {
  local want="belongs at topo's crate root"
  gate_selftest_clean
  gate_selftest_case --also "splitting/mod.rs:2: names boolean: join" "$want" plant_door
  gate_selftest_case --also "names boolean: kept" "$want" plant_renamed
  gate_selftest_case --also "names splitting: cut" "$want" plant_group
  gate_selftest_case --also "names splitting: splitting" "$want" plant_engine
  gate_selftest_case --also "names boolean: boolean" "$want" plant_super
  gate_selftest_case --also "names boolean: Op" "$want" plant_test
  gate_selftest_case --also "a glob of the crate root" "$want" plant_glob
  gate_selftest_case --also "declares a crate-visible item" "$want" plant_crate
  gate_selftest_case --also "declares a crate-visible item" "$want" plant_super_root
  gate_selftest_case "no name was compared" plant_no_doors
  gate_selftest_passes "the crate root naming both engines' doors" plant_root_reads
  gate_selftest_passes "a field and another module's item of a door's name" plant_a_field
  printf '%s selftest OK: passes a clean tree, the root naming doors, and a like name that is no door; fires on a door by path, rename, group, engine path, super path and from a test, on a glob of the root, on a crate-visible item of either spelling, and on a lib.rs with no door to read\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
