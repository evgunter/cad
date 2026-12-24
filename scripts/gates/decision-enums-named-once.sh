#!/usr/bin/env bash
# decision-enums-named-once.sh — no crate declares two decision enums of
# one name.
#
# WHY. A decision's text key is `<crate>::<Enum>::<Variant>`
# (`geom_core::decisions!`), and it holds no module. Two enums of one
# name in two modules of one crate would so share the keys of the
# variants they both have, and their samples would merge in the K stream
# and under one row of `docs/predicate-dimension-audit.md`. rustc
# refuses two of one name in one module and nothing across modules.
#
# WHAT IT READS: every `decisions! { … enum NAME` under `crates/*/src`,
# `#[cfg(test)]` modules included, since they are built into the same
# crate and take the same prefix.
#
# WHAT IT CANNOT SEE:
#   * an enum declared through a macro that calls `decisions!` with a
#     `$name`, and one that implements `Decision` by hand;
#   * a decision enum in a `tests/` binary, whose prefix is the binary's
#     name (`all`), so that two crates' tests would share it: a test's
#     decisions reach no recorder that outlives it.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# Reads the code view (`path:line:text`) on stdin; prints each
# declaration whose crate has another of its name, grouped by name.
# shellcheck disable=SC2016
REPEATS='
import collections, re, sys
OPEN = re.compile(r"\bdecisions!\s*\{\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?enum\s+(\w+)")
code = collections.OrderedDict()
for record in sys.stdin:
    path, line, text = record.rstrip("\n").split(":", 2)
    code.setdefault(path, []).append((int(line), text))
found = collections.defaultdict(list)
total = 0
for path, lines in code.items():
    starts, length = [], 0
    for number, t in lines:
        starts.append((length, number))
        length += len(t) + 1
    text = "\n".join([t for _, t in lines] + [""])
    for m in OPEN.finditer(text):
        total += 1
        at = max(n for s, n in starts if s <= m.start(1))
        found[path.split("/")[1], m.group(1)].append(f"{path}:{at}: enum {m.group(1)}")
print(total)
for (crate, name), sites in sorted(found.items()):
    if len(sites) > 1:
        print("\n".join(sites))
'

gate() {
  gate_require_crate_sources
  GATE_SCAN_FILES=${#GATE_SOURCE_FILES[@]}
  local out total repeats named=()
  # A file that does not spell the macro's name declares nothing with it.
  mapfile -t named < <(gate_grep -l 'decisions' "${GATE_SOURCE_FILES[@]}")
  if ! out=$(gate_rust_code ${named[@]+"${named[@]}"} | python3 -c "$REPEATS"); then
    gate_error "$(gate_name): the reader failed under $PWD (its own message is above, if it had one), so no declaration was compared, which is not a pass"
    exit 1
  fi
  total=${out%%$'\n'*}
  repeats=$(printf '%s\n' "$out" | tail -n +2)
  if [ -n "$repeats" ]; then
    printf '%s\n' "$repeats"
    gate_error "two decision enums of one name in one crate (above) share the keys <crate>::<Enum>::<Variant>: rename one after the door it belongs to"
    exit 1
  fi
  gate_ok "no crate declares two decision enums of one name ($total declared)"
}

declare_enum() {
  mkdir -p "$(dirname "$1")"
  printf 'geom_core::decisions! {\n    /// What it reads.\n    #[non_exhaustive]\n    pub(crate) enum %s {\n        /// One.\n        One,\n    }\n}\n' "$2" >> "$1"
}

plant_repeat_across_modules() {
  declare_enum "$1/crates/planted/src/near.rs" TouchRead
  declare_enum "$1/crates/planted/src/far.rs" TouchRead
}

plant_one_name_in_two_crates() {
  declare_enum "$1/crates/planted/src/lib.rs" TouchRead
  declare_enum "$1/crates/other/src/lib.rs" TouchRead
}

plant_repeat_in_a_comment() {
  declare_enum "$1/crates/planted/src/near.rs" TouchRead
  printf '// decisions! { enum TouchRead { One } }\n' > "$1/crates/planted/src/far.rs"
}

plant_an_enum_of_another_kind() {
  declare_enum "$1/crates/planted/src/near.rs" TouchRead
  printf 'decisions! {\n    One => near::One;\n}\npub enum TouchRead { One }\n' \
    > "$1/crates/planted/src/far.rs"
}

gate_selftest() {
  local want="two decision enums of one name"
  gate_selftest_clean
  gate_selftest_case "$want" plant_repeat_across_modules
  gate_selftest_passes "one name in two crates" plant_one_name_in_two_crates
  gate_selftest_passes "a declaration named only in a comment" plant_repeat_in_a_comment
  gate_selftest_passes "an enum no decisions! declares" plant_an_enum_of_another_kind
  printf '%s selftest OK: passes a clean tree, one name in two crates, a comment and an ordinary enum; fires on one name in two modules of a crate\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
