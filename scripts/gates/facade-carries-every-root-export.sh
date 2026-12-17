#!/usr/bin/env bash
# facade-carries-every-root-export.sh — every name the document layer
# (`editor-core`) and the profile layer (`profile`) export at their crate
# ROOT is carried by the pncad façade: some `pub use <layer>::…`
# statement in `crates/pncad/src` names it. ONE home; ci.yml's `lint` job
# runs every gate in this directory.
#
# THE RULE (PR 9505, Ev approved). The two layers' roots export exactly
# what the façade carries. A name the façade does not carry is interior,
# and is reached by its module path (`editor_core::resolve::MeshPick`,
# `profile::validate::ErrorPlaces`), never lifted to the root; a name
# whose reason to stay interior is not obvious says so in one doc line
# on its item. So there is no list of interior names to keep: the root
# IS the carried surface, and this gate holds the one direction a list
# used to (pncad's `NOT_CARRIED` / `PROFILE_NOT_CARRIED`). The other
# direction, a carried name the root no longer exports, is the
# compiler's: the façade's `pub use` stops building.
#
# It is a gate and not a test in pncad's suite because a source-reading
# check runs inside the merge gate on every PR that can change what it
# reads (`scripts/gates/README.md`), and a cargo test reading another
# crate's files is not run by a PR that edits only that crate.
#
# WHAT IS READ, comments and literals blanked (`rust_strip.blank`):
#  - each layer's `src/lib.rs`: the leaves of every column-0 `pub use`
#    statement (an `as` alias counts as its alias) and every column-0
#    `pub struct|enum|fn|trait|type|const|static|union` it declares. A
#    `pub mod` is not an export: modules are the interior's paths. An
#    item or statement behind a `#[cfg(…)]` naming `test` or the
#    `test-support` feature is not read: no consumer's build turns those
#    on, so the name does not exist one hop past the façade. Any other
#    gate (`interval`, `debug_assertions`) is a shipped configuration,
#    and its names are read.
#  - every `crates/pncad/src/**/*.rs`: the leaves of every `pub use`
#    statement rooted at the layer (`editor_core::…`, `::editor_core::…`,
#    `profile::…`), at any depth of a brace list.
#
# WHAT IT CANNOT SEE:
#  1. A carried leaf is matched by its spelling, not its origin: the
#     façade carrying a SUBMODULE's `Foo` counts as carrying a root `Foo`.
#  2. A public name reachable only by module path is interior by the
#     rule, and is not read: a new `pub` item never lifted to the root is
#     silently interior. That fails safe (missing from the façade, not
#     leaked through it).
#  3. A `pub use` assembled by a macro.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

gate() {
  local layer
  for layer in crates/editor-core/src/lib.rs crates/profile/src/lib.rs; do
    gate_require_file "$layer"
  done
  [ -d crates/pncad/src ] || { gate_error "$(gate_name): crates/pncad/src is not there under $PWD — the gate read no façade, which is not a pass"; exit 1; }
  local report status=0
  report=$(python3 - <<'PY'
import glob, os, re, sys

sys.path.insert(0, os.environ["GATE_LIB_DIR"])
import rust_strip  # noqa: E402

LAYERS = [("editor_core", "crates/editor-core/src/lib.rs", 150), ("profile", "crates/profile/src/lib.rs", 40)]


def split_top(inner):
    parts, depth, start = [], 0, 0
    for i, c in enumerate(inner):
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
        elif c == "," and depth == 0:
            parts.append(inner[start:i])
            start = i + 1
    parts.append(inner[start:])
    return [p.strip() for p in parts if p.strip()]


def leaves(tree):
    """The names a `use` tree introduces (an alias counts as its alias)."""
    tree = " ".join(tree.split())
    at = tree.find("{")
    if at < 0:
        alias = re.search(r"\sas\s+(\w+)$", tree)
        if alias:
            return [alias.group(1)]
        leaf = tree.rsplit("::", 1)[-1].strip()
        return [] if leaf in ("self", "*") else [leaf]
    out = []
    for part in split_top(tree[at + 1:tree.rfind("}")]):
        out += leaves(part)
    return out


def gated(code, at):
    """Whether the item or statement starting at `at` is behind a
    `#[cfg(…)]` naming `test` or the `test-support` feature: its
    attributes run back to the end of the previous item. The feature's
    name is a literal, which the blanked view erases, so its gate is
    read off the raw text at the same offsets."""
    head = code[:at]
    prev = max(head.rfind(";"), head.rfind("}"))
    attrs = RAW[prev + 1:at]
    return any(re.search(r"\btest\b|\"test-support\"", a) for a in re.findall(r"#\[cfg\((.*?)\)\]", attrs, re.S))


def exports(path):
    global RAW
    RAW = open(path, encoding="utf-8").read()
    code = rust_strip.blank(RAW)
    out = set()
    for m in re.finditer(r"(?m)^pub use\s+([^;]*);", code):
        if not gated(code, m.start()):
            out.update(leaves(m.group(1)))
    for m in re.finditer(r"(?m)^pub\s+(?:struct|enum|fn|trait|type|const|static|union)\s+(\w+)", code):
        if not gated(code, m.start()):
            out.add(m.group(1))
    return out


def carried(layer):
    out = set()
    for path in sorted(glob.glob("crates/pncad/src/**/*.rs", recursive=True)):
        code = rust_strip.blank(open(path, encoding="utf-8").read())
        for m in re.finditer(r"(?<![\w(])pub use\s+(?:::)?" + layer + r"::([^;]*);", code):
            out.update(leaves(m.group(1)))
    return out


for layer, path, floor in LAYERS:
    names = exports(path)
    if len(names) <= floor:
        print(f"FLOOR {path}: read only {len(names)} root exports (floor {floor}) — its shape changed and the gate was about to pass vacuously")
        continue
    have = carried(layer)
    for name in sorted(names - have):
        print(f"UNCARRIED {layer}::{name} ({path})")
    print(f"READ {layer} {len(names)}")
PY
  ) || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the root-export walk" "$status" "What it did not read is unknown."
  local failed=0
  if grep -q '^FLOOR ' <<<"$report"; then
    grep '^FLOOR ' <<<"$report"
    gate_error "a layer's root read below its floor (above): the scan no longer reads the surface it guards"
    failed=1
  fi
  if grep -q '^UNCARRIED ' <<<"$report"; then
    grep '^UNCARRIED ' <<<"$report"
    gate_error "a layer's root exports a name the pncad façade does not carry (above): carry it through a \`pub use\` in crates/pncad/src, or take it off the root and reach it by its module path (one doc line on the item if the reason it stays interior is not obvious)"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "every root export of editor-core and profile is carried by the façade ($(grep '^READ ' <<<"$report" | awk '{print $2 " " $3}' | paste -sd, -))"
}

# The fixture: two layer roots and a façade that carries all of each.
gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/editor-core/src" "$1/crates/profile/src" "$1/crates/pncad/src"
  local i ec="" pr=""
  for i in $(seq 1 160); do ec="$ec E$i,"; done
  for i in $(seq 1 45); do pr="$pr P$i,"; done
  {
    printf 'pub mod eval;\nmod hidden;\n'
    printf 'pub use eval::{%s};\n' "$ec"
    printf '#[cfg(feature = "test-support")]\npub use eval::Planted;\n'
    printf 'pub(crate) use eval::Inner;\n'
  } > "$1/crates/editor-core/src/lib.rs"
  {
    printf 'pub mod validate;\n'
    printf 'pub use validate::{%s};\n' "$pr"
    printf '/// Declared.\npub fn declared() {}\n'
    printf '#[cfg(any(test, feature = "test-support"))]\npub use validate::{LANDING as READ_BACK};\n'
  } > "$1/crates/profile/src/lib.rs"
  {
    printf 'pub use editor_core::{\n    %s\n};\n' "$ec"
    printf 'pub use profile::{%s declared};\n' "$pr"
  } > "$1/crates/pncad/src/document.rs"
}

plant_uncarried() {
  printf 'pub use eval::Interior;\n' >> "$1/crates/editor-core/src/lib.rs"
}

plant_uncarried_in_a_list() {
  sed -i 's/pub use eval::{/pub use eval::{Interior, /' "$1/crates/editor-core/src/lib.rs"
}

plant_uncarried_declared() {
  printf '/// A root item.\npub struct Rooted;\n' >> "$1/crates/profile/src/lib.rs"
}

plant_uncarried_alias() {
  printf 'pub use validate::Original as Renamed;\n' >> "$1/crates/profile/src/lib.rs"
  printf 'pub use profile::validate::Original;\n' >> "$1/crates/pncad/src/document.rs"
}

# A carrier that is prose, a string, or a `use` that is not `pub` carries
# nothing.
plant_carried_in_prose_only() {
  printf 'pub use eval::Interior;\n' >> "$1/crates/editor-core/src/lib.rs"
  printf '// pub use editor_core::Interior;\nconst S: &str = "pub use editor_core::Interior;";\nuse editor_core::Interior;\n' >> "$1/crates/pncad/src/document.rs"
}

plant_carried_nested() {
  printf 'pub use eval::Interior;\n' >> "$1/crates/editor-core/src/lib.rs"
  printf 'pub use ::editor_core::{eval::{Interior}};\n' >> "$1/crates/pncad/src/lib.rs"
}

plant_uncarried_shipped_gate() {
  printf '#[cfg(feature = "interval")]\npub use eval::Certified;\n' >> "$1/crates/editor-core/src/lib.rs"
}

plant_below_floor() {
  printf 'pub mod eval;\npub use eval::E1;\n' > "$1/crates/editor-core/src/lib.rs"
}

plant_no_layer() {
  rm "$1/crates/profile/src/lib.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "does not carry" plant_uncarried
  gate_selftest_case "does not carry" plant_uncarried_in_a_list
  gate_selftest_case "does not carry" plant_uncarried_declared
  gate_selftest_case "does not carry" plant_uncarried_alias
  gate_selftest_case "does not carry" plant_carried_in_prose_only
  gate_selftest_case "does not carry" plant_uncarried_shipped_gate
  gate_selftest_case "below its floor" plant_below_floor
  gate_selftest_case "does not exist" plant_no_layer
  gate_selftest_passes "a name carried through a nested list under an absolute path" plant_carried_nested
  printf '%s selftest OK: passes a clean fixture (a cfg-gated export, a pub(crate) use, a private and a pub mod, an aliased gated export) and a nested absolute carrier; fires on an uncarried statement, list leaf, root declaration, alias and interval-gated export, a carrier in prose, a string or a plain use, a root below its floor, and a missing layer\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
