#!/usr/bin/env bash
# engine-leaves.sh — `topo`'s operation directories are leaves, their
# breaches counted per file and only falling. ONE home; ci.yml's `lint`
# job runs every gate in this directory.
#
# THE RULE is `[topo.homes]` in crates/topo/README.md: `boolean/` and
# `splitting/` are leaves — nothing outside an engine names it, neither
# names the other, and an engine declares nothing crate-wide that is not
# a `pub` door.
#
# So the sites that break it today are COUNTED per (kind, file), and a
# count only falls: the same counter runs on the base's tree
# (`GATE_BASE`, lib.sh's `gate_base_tree`) and `census_ratchet.py` reds
# any (kind, file) that rose. No table holds them, so the
# change that clears a site does nothing else. A file git moved keeps its
# base count; a file split from another names it in a
# `// census-origin: OLD_PATH` comment and is summed with it. The one
# rise admitted is a reader's (`names-*`) at a site marked
# `// engine-leaves: row work/<program>/<id>` (on its line or in the
# comment block above it), the row whose move retires it;
# `pin-cites-an-open-row.sh` holds that row open, and the green line
# names each cited rise. A name that becomes AMBIGUOUS is a rise too
# (listing it takes every bare use out of the count), admitted only by a
# `// engine-leaves: ambiguous NAME work/<program>/<id>` comment naming
# the row that retires the namesake.
#
# WHAT IT COUNTS, in every file of crates/topo/src, test code included
# (comments and literals stripped, `gate_rust_code`): a path through an
# engine's module, and every occurrence of an item the engine DECLARES,
# by name, however it reached scope — so a hub's re-export, `use
# super::X`, a glob and the root's own `pub use` are all the same site.
# By name is sound only while every item is spelled by its own name, so a
# second name for one (`use … as Q`, `use crate as C`, `type Q = …`, a
# macro spelling the engine) is refused outright. A name also declared
# outside the engines cannot be told apart by name: it is AMBIGUOUS,
# counted only where a path or an import through the engine spells it.
# The counter, its kinds, and what it can and cannot see, are
# `engine_leaves.py`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
CENSUS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/engine_leaves.py"

MANIFEST=crates/topo/Cargo.toml
RULE='`[topo.homes]` (crates/topo/README.md): a red here means that what you need belongs at the root or below. The item named is a reading the engine hosts, so move it out of the engine to the crate root (to geom-brep if it takes no body); do not move the reader into the engine'

# The counter over the tree at the working directory (lib.sh, "THE
# BASE'S CENSUS").
census_of_tree() {
  gate_require_file "$MANIFEST"
  local files
  mapfile -t files < <(find crates/topo/src -type f -name '*.rs' 2>/dev/null | sort)
  GATE_SCAN_FILES=${#files[@]}
  if [ "$GATE_SCAN_FILES" -eq 0 ]; then
    gate_error "$(gate_name): no .rs file under crates/topo/src in $PWD — the gate scanned nothing, which is not a pass"
    exit 1
  fi
  gate_rust_code "${files[@]}" | GATE_ROW_CITATION_ERE="$GATE_ROW_CITATION_ERE" python3 "$CENSUS" "$MANIFEST" "$@"
}

gate() {
  local report now=$GATE_VIEW_FILE.census-now raised=$GATE_VIEW_FILE.raised
  local base_note="no base given (GATE_BASE unset), so no count was compared with one"
  local based=false
  gate_base_census_start 'crates/topo/src/**' crates/topo/Cargo.toml && based=true
  if ! census_of_tree ${LINES_FOR:+--lines "$LINES_FOR"} > "$now"; then
    gate_error "$(gate_name): the counter failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  report=$(cat "$now")
  if ! grep -q '^TOTAL [0-9]' <<<"$report"; then
    gate_error "$(gate_name): the counter exited without its TOTAL line — it did not finish its census, which is not a pass"
    exit 1
  fi
  : > "$raised"
  if [ "$based" = true ]; then
    gate_base_census_compare "$now" "$raised" crates/topo/src
    base_note="none above $GATE_BASE_READ"
  fi
  grep '^LINES ' <<<"$report" || true
  local failed=0
  if grep -qE '^RAISED (names|boolean-names|splitting-names)' "$raised"; then
    grep -E '^RAISED (names|boolean-names|splitting-names)' "$raised"
    gate_error "an engine is named more often than before this change (above; engine-leaves.sh --lines FILE lists a file's counted sites) — $RULE. Move the code; do not raise the count. A reader's site rises only where a move row retires it: mark it \`// engine-leaves: row work/<program>/<id>\`. A file moved by git keeps its base count; a file split from another names it (\`// census-origin: OLD_PATH\`)"
    failed=1
  fi
  if grep -q '^RAISED refused-binding' "$raised"; then
    grep '^RAISED refused-binding' "$raised"
    gate_error "a second name is bound to an engine item or module, or to this crate (above: \`use … as Q\`, \`use crate as C\` or \`use topo as C\`, \`extern crate self\`, \`::topo::\`, \`type Q = …\` or a macro spelling the engine at any depth, \`#[macro_use]\` on or inside an engine, or a lib.rs re-export of an engine module). This gate counts an engine item by its own name, so a binding that renames it is refused outright: spell the item by its name"
    failed=1
  fi
  if grep -q '^RAISED crate-visible' "$raised"; then
    grep '^RAISED crate-visible' "$raised"
    gate_error "an engine declares an item crate-wide (above). An engine's \`pub\` items are its doors and it declares nothing \`pub(crate)\` (\`[topo.homes]\`): make it a \`pub\` door, or private to the engine — \`pub(in crate::<engine>)\` or narrower (in an engine's mod.rs, \`pub(super)\` is crate-wide). No row admits this rise"
    failed=1
  fi
  if grep -q '^RAISED ambiguous' "$raised"; then
    grep '^RAISED ambiguous' "$raised"
    gate_error "a name an engine declares is newly declared outside it too (above), which takes every bare use of it out of the count: rename the namesake, or mark the row that retires it (\`// engine-leaves: ambiguous NAME work/<program>/<id>\`)"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  if grep -q '^CITED ' "$raised"; then
    grep '^CITED ' "$raised"
    base_note="no unmarked rise above $GATE_BASE_READ; $(grep -c '^CITED ' "$raised") cited rise(s), listed above"
  fi
  gate_ok "the engines' doors named at no more sites than the base ($(sed -n 's/^TOTAL //p' <<<"$report") sites in all); counts: $base_note"
}

# THE FIXTURE: a root naming one engine item through a full path, beside
# near misses every case below must keep quiet.
gate_plant_clean() {
  local t="$1/crates/topo"
  mkdir -p "$t/src/boolean" "$t/src/splitting"
  printf '[package]\nname = "topo"\n[dependencies]\ngeom-brep = { path = "." }\n' > "$t/Cargo.toml"
  printf 'pub mod boolean;\npub mod splitting;\nmod reader;\nmod other;\npub use boolean::{Op, union, Shared};\n' > "$t/src/lib.rs"
  {
    printf 'pub enum Op { A }\npub fn union() {}\npub(super) fn wide() {}\nmod zip;\npub mod gear;\n'
    printf 'pub struct Shared;\nmacro_rules! private_rule { () => {} }\n#[macro_export]\nmacro_rules! mk { () => {} }\n'
  } > "$t/src/boolean/mod.rs"
  printf 'pub(super) fn run() {}\npub(in crate::boolean) struct Inner;\n' > "$t/src/boolean/zip.rs"
  printf 'pub fn turn() {}\n' > "$t/src/boolean/gear.rs"
  printf 'pub struct Plane;\npub fn cut() {}\n' > "$t/src/splitting/mod.rs"
  {
    printf 'pub fn read() { let _ = crate::boolean::Op::A; }\npub struct Side;\n'
    printf 'fn local(union: u8) -> u8 { union }\n'
    printf 'fn near(x: &S) { x.union(); geom_brep::union(); private_rule!(); }\n'
    printf 'fn generic<T: Tr>() { T::union(); Self::union(); }\n'
    printf 'use geom_brep::Shared as GShared; fn ext() -> GShared { todo!() }\n'
  } > "$t/src/reader.rs"
  printf 'pub struct Shared;\nuse geom_brep::Op;\nfn bare() -> Op { todo!() }\n' > "$t/src/other.rs"
  commit_base "$1"
}

# The fixture is a repository whose last commit is the base the
# self-test's GATE_BASE=HEAD names; what a case plants after it is the
# change.
commit_base() {
  git -C "$1" init -q
  git -C "$1" add -A
  git -C "$1" -c user.name=gate -c user.email=gate@localhost commit -qm base
}

append() { printf '%s\n' "$2" >> "$1/crates/topo/src/$3"; }

# Each mechanism the count relies on, asserted at the count it gives
# against the base: a broken mechanism moves the count, and the case
# fails.
plant_glob_through_engine() { append "$1" 'mod g { use crate::boolean::*; fn a() { union(); let _: Shared; } }' other.rs; }
plant_super_glob() {
  append "$1" 'mod p { use crate::boolean::Shared; mod c { use super::*; fn a(_: Shared) {} } }' other.rs
}
plant_module_through() {
  append "$1" 'mod t { use crate::boolean::gear; use gear::Shared; fn a() { gear::turn(); let _: Shared; } }' other.rs
}
plant_root_reexport_ambiguous() { append "$1" 'fn a(_: crate::Shared) {}' other.rs; }
plant_fn_triggers() { append "$1" 'fn a() { union::<u8>(); mk!(); crate::union; }' other.rs; }
# A decision enum: its name is an item (an engine's, named from outside,
# is a site), and its variants are nobody's.
plant_decisions_engine() {
  append "$1" 'geom_core::decisions! { pub enum Asked { First } }' boolean/gear.rs
  append "$1" 'fn a() { let _ = Asked::First; }' other.rs
}
plant_decisions_variant() { append "$1" 'geom_core::decisions! { pub enum Mine { Op, Inner } } fn a() { let _ = Mine::Op; }' reader.rs; }
plant_capital_head() { append "$1" 'fn a() { Unknown::union(); }' other.rs; }

plant_root_path_long()   { append "$1" 'use crate::Shared::{A, B}; fn a() { let _ = crate::Shared::A; }' other.rs; }
plant_super_to_root()    {
  append "$1" 'use super::Shared::X; fn a(_: super::Shared) {} mod m { fn b(_: super::super::Shared) {} }' other.rs
}
plant_topo_path()        { append "$1" 'fn a(_: topo::Shared, _: topo::Op) {}' other.rs; }
plant_local_const()      { append "$1" 'fn a() { const X: crate::Op = crate::Op::A; }' other.rs; }
plant_assoc_type()       { append "$1" 'impl Tr for S { type Out = crate::Op; }' other.rs; }
plant_alias_of_crate()   { append "$1" 'fn a() { crate::boolean::union(); }' reader.rs; }
plant_nested_hub()       { append "$1" 'mod hub { pub use crate::boolean::Op; }' lib.rs; }
plant_super_import()     { append "$1" 'use super::Op;' reader.rs; }
plant_root_glob()        { append "$1" 'use crate::*; fn a() { union(); }' reader.rs; }
plant_root_reexport()    { append "$1" 'fn a() -> crate::Op { crate::Op::A }' reader.rs; }
plant_cross_engine()     { append "$1" 'use crate::boolean::Op;' splitting/mod.rs; }
plant_cross_by_name()    { append "$1" 'fn a() { crate::cut(); }' boolean/zip.rs; }
plant_crate_visible()    { append "$1" 'pub(crate) fn leak() {}' boolean/zip.rs; }
plant_super_from_mod()   { append "$1" 'pub(super) fn leak() {}' splitting/mod.rs; }
plant_site_gone()        { sed -i 's/crate::boolean::Op::A/0/' "$1/crates/topo/src/reader.rs"; }
plant_ambiguous()        { append "$1" 'pub struct Plane;' reader.rs; }
plant_mod_boolean()      { append "$1" 'mod boolean {}' reader.rs; }

plant_use_crate_as()     { append "$1" 'use crate as c;' other.rs; }
plant_use_crate_self_as() { append "$1" 'use crate::{self as r};' other.rs; }
plant_super_self_as()    { append "$1" 'use super::{self as s};' other.rs; }
plant_use_topo_as()      { append "$1" 'use topo as t;' other.rs; }
plant_macro_use_engine() { sed -i 's/^pub mod boolean;/#[macro_use]\npub mod boolean;/' "$1/crates/topo/src/lib.rs"; }
plant_macro_use_inside() { append "$1" '#[macro_use] mod inner {}' boolean/zip.rs; }
plant_local_type_alias() { append "$1" 'fn a() { type Q = crate::Op; }' other.rs; }
plant_local_macro()      { append "$1" 'fn a() { macro_rules! m { () => { crate::Op::A } } }' other.rs; }
plant_lib_module_reexport() { append "$1" 'pub(crate) use boolean::gear;' lib.rs; }
plant_extern_self()      { append "$1" 'extern crate self as topo;' other.rs; }
plant_leading_colons()   { append "$1" 'fn a() { ::topo::boolean::union(); }' other.rs; }
plant_rename_item()      { append "$1" 'use crate::boolean::Op as Q;' other.rs; }
plant_rename_module()    { append "$1" 'use crate::boolean as b;' other.rs; }
plant_rename_root()      { append "$1" 'use crate::Shared as S;' other.rs; }
plant_rename_in_lib()    { sed -i 's/pub use boolean::{Op, union, Shared};/pub use boolean::{Op as Operation, union, Shared};/' "$1/crates/topo/src/lib.rs"; }
plant_type_alias()       { append "$1" 'type Q = crate::boolean::Op;' other.rs; }
plant_macro_path()       { append "$1" 'macro_rules! op { () => { $crate::boolean::Op::A } }' other.rs; }

add_site() { append "$1" 'fn more() { crate::boolean::union(); }' reader.rs; }
plant_cited()        { append "$1" 'fn more() { crate::boolean::union(); }  // engine-leaves: row work/onecopy/move-row' reader.rs; }
plant_cited_above()  { append "$1" '// engine-leaves: row work/onecopy/move-row'$'\n''// (the move that retires it)'$'\n''fn more() { crate::boolean::union(); }' reader.rs; }
plant_cited_other()  { append "$1" 'pub(super) fn wider() {}  // engine-leaves: row work/onecopy/move-row' boolean/mod.rs; }
plant_ambiguous_cited() { append "$1" 'pub struct Plane; // engine-leaves: ambiguous Plane work/onecopy/rename-row' reader.rs; }
plant_moved() { git -C "$1" mv crates/topo/src/reader.rs crates/topo/src/reader_moved.rs; }
plant_moved_raised() { plant_moved "$1"; append "$1" 'fn more() { crate::boolean::union(); }' reader_moved.rs; }
# `read` moves out of reader.rs into a new file that names it, or not.
split() {
  { if [ -n "$2" ]; then printf '// census-origin: crates/topo/src/reader.rs\n'; fi
    printf 'pub fn read() { let _ = crate::boolean::Op::A; }\n'; } > "$1/crates/topo/src/half.rs"
  sed -i 's/crate::boolean::Op::A/0/' "$1/crates/topo/src/reader.rs"
}
plant_split_named()   { split "$1" named; }
plant_split_unnamed() { split "$1" ""; }
plant_repo_without_base() { rm -rf "$1/.git"; git -C "$1" init -q; }

# selftest_green WHAT WANT PLANTER — a case that passes AND names WANT in
# its green log.
selftest_green() {
  local what=$1 want=$2 tmp out
  shift 2
  tmp=$(mktemp -d)
  gate_plant_clean "$tmp"
  "$@" "$tmp"
  out=$("$0" --root "$tmp" 2>&1) || { printf 'SELFTEST FAILED: %s reds:\n%s\n' "$what" "$out" >&2; rm -rf "$tmp"; exit 1; }
  rm -rf "$tmp"
  case "$out" in
    *"$want"*"1 cited rise(s), listed above"*) ;;
    *) printf 'SELFTEST FAILED: %s passed without naming itself in the green log:\n%s\n' "$what" "$out" >&2; exit 1 ;;
  esac
}

gate_selftest() {
  export GATE_BASE=HEAD
  gate_selftest_clean
  gate_selftest_without_tool python3 "the counter failed"
  gate_selftest_with_broken_tool python3 "without its TOTAL line" '"$GATE_REAL_TOOL" "$@" | sed "/^TOTAL/d"'
  local p n
  for p in plant_glob_through_engine:3 plant_super_glob:2 plant_module_through:4 plant_root_reexport_ambiguous:1 \
      plant_fn_triggers:3 plant_capital_head:1 plant_root_path_long:3 plant_super_to_root:3 plant_topo_path:2 \
      plant_local_const:2 plant_assoc_type:1 plant_decisions_engine:1; do
    n=${p#*:}
    gate_selftest_case --also "RAISED names-boolean crates/topo/src/other.rs: 0 -> $n" "Move the code" "${p%:*}"
  done
  for p in plant_alias_of_crate plant_nested_hub plant_super_import plant_root_glob plant_root_reexport; do
    gate_selftest_case --also "RAISED names-boolean" "Move the code" "$p"
  done
  gate_selftest_case --also "RAISED splitting-names-boolean" "Move the code" plant_cross_engine
  gate_selftest_case --also "RAISED boolean-names-splitting" "Move the code" plant_cross_by_name
  gate_selftest_case --also "RAISED crate-visible crates/topo/src/boolean/zip.rs: 0 -> 1" "private to the engine" plant_crate_visible
  gate_selftest_case --also "RAISED crate-visible crates/topo/src/splitting/mod.rs: 0 -> 1" "private to the engine" plant_super_from_mod
  gate_selftest_passes "a site gone, with nothing else edited" plant_site_gone
  gate_selftest_passes "a decision enum whose variant shares an engine item's name" plant_decisions_variant
  gate_selftest_case --also "RAISED ambiguous Plane: 0 -> 1" "newly declared outside it" plant_ambiguous
  gate_selftest_case "declares a module named boolean" plant_mod_boolean
  gate_selftest_case --also "RAISED names-boolean crates/topo/src/reader.rs: 1 -> 2" "Move the code" add_site
  selftest_green "a reader's rise marked on its line" \
    "CITED names-boolean crates/topo/src/reader.rs: 1 -> 2 (work/onecopy/move-row)" plant_cited
  selftest_green "a reader's rise marked in the comment above it" \
    "CITED names-boolean crates/topo/src/reader.rs: 1 -> 2 (work/onecopy/move-row)" plant_cited_above
  gate_selftest_case --also "RAISED crate-visible crates/topo/src/boolean/mod.rs: 1 -> 2" "No row admits" plant_cited_other
  selftest_green "a new ambiguous name marked with its row" \
    "CITED ambiguous Plane: 0 -> 1 (work/onecopy/rename-row)" plant_ambiguous_cited
  gate_selftest_passes "a file git moved, its base count under the new path" plant_moved
  gate_selftest_case --also "RAISED names-boolean crates/topo/src/reader_moved.rs: 1 -> 2" "Move the code" plant_moved_raised
  gate_selftest_passes "a site moved into a file that names its origin" plant_split_named
  gate_selftest_case --also "RAISED names-boolean crates/topo/src/half.rs: 0 -> 1" "Move the code" plant_split_unnamed
  gate_selftest_case "is not a commit" plant_repo_without_base
  gate_selftest_main_merge add_site "Move the code" \
    "RAISED names-boolean crates/topo/src/reader.rs: 2 -> 4" "RAISED names-boolean crates/topo/src/reader.rs: 4 -> 5"
  GATE_BASE='' gate_selftest_passes "a new site with no base to compare (GATE_BASE unset)" add_site
  for p in plant_use_crate_as plant_use_crate_self_as plant_super_self_as plant_extern_self plant_leading_colons \
      plant_rename_item plant_rename_module plant_rename_root plant_rename_in_lib plant_type_alias \
      plant_macro_path plant_use_topo_as plant_macro_use_engine plant_macro_use_inside plant_local_type_alias \
      plant_local_macro plant_lib_module_reexport; do
    gate_selftest_case --also "RAISED refused-binding" "refused outright" "$p"
  done
  unset GATE_BASE
  printf '%s selftest OK: passes the fixture against itself with near misses (a field, a local, a method, a type parameter, Self, another crate'"'"'s item bare and renamed, a private macro), a site gone with no other edit, a file git moved, a site moved into a file naming its origin, a new site with no base given, and a reader'"'"'s rise or a new ambiguous name marked with its row (each named in the green log); against the base, counts each mechanism exactly (a glob through the engine, use super::*, a module bound through the engine, a root re-export of an ambiguous name, a crate::Name::… path of any length, super:: and super::super:: climbing to the root, topo:: as crate::, a fn-local const, an associated type in an impl, f::<, mk! and a path-qualified fn, an unknown capitalised head) and fires on an engine named through a full path, a hub nested in lib.rs, use super::X, a root glob and a root re-export, across engines by path and by name, on crate-wide visibility (pub(super) in an engine mod.rs included, and marked with a row), on an unmarked reader rise, a moved file whose count rose and a split half naming no origin, on a new ambiguous name, on a module named boolean, and on every refused binding (use crate as, use topo as, #[macro_use] on an engine or inside one, a lib.rs re-export of an engine module, a type alias or macro inside a fn body, use crate::{self as}, use super::{self as} at the root, extern crate self, ::topo::, an item, module or root re-export renamed, a lib.rs re-export renamed, a type alias, a macro spelling the engine); refuses a base that is not a commit; diagnoses a counter that cannot run or that ends without its TOTAL\n' "$(gate_name)"
}

# `--lines FILE` (relative to crates/topo/src) lists that file's counted
# sites by kind; the gate's own arguments are the rest.
LINES_FOR=
GATE_ARGV=()
while [ $# -gt 0 ]; do
  if [ "$1" = --lines ] && [ $# -ge 2 ]; then LINES_FOR=$2; shift 2; else GATE_ARGV+=("$1"); shift; fi
done
gate_parse_args ${GATE_ARGV[@]+"${GATE_ARGV[@]}"}
gate_main
