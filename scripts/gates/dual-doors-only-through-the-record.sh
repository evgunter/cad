#!/usr/bin/env bash
# dual-doors-only-through-the-record.sh — a dual scalar is instantiated
# in production code only on the evaluation service's record-bound path.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE SUBJECT. A dual's finished body is the base scalar's finish of
# the dual body's copy beside it (`topo::OverBase`, DUAL-DESIGN DL3),
# and the sensitivity request still reads a dual run beside its
# base-scalar build of record (`editor_core::evaluate_recorded`), which
# refuses every node the record refused. This gate holds that no
# production caller reaches topo's or sweep's doors at a dual another
# way: production code names a concrete dual only in the HOMES below.
#
# WHAT IS READ AS AN INSTANTIATION, over `lib.sh`'s code-only statement
# view of production code (`--skip-cfg-test`; comments and string
# literals are gone):
#   - the aliases `Dual64`, `DualInterval`, `DualProbe`;
#   - `Dual<X>` or `Dual::<X>` with a type argument longer than one
#     character (a concrete scalar; a one-letter generic `Dual<T>` is an
#     impl over every base, not an instantiation);
#   - a struct literal `Dual {` and an associated path `Dual::name`;
#   - a rename `Dual as …` (and of either alias), through which a file
#     would name a dual without the token.
#
# AND A DUAL BUILT AS `Self`. An `impl … for Dual<B, D>` names no
# concrete dual, and `Self::still(x)` in one still says that `x` does not
# move. So a dual's constructor on `Self` (`still`, `constant`, `new`,
# `variable`, or a literal `Self {`) stands, outside the homes, only in
# the files of DUAL_SELF_HOMES, where review has read what each tangent is.
#
# THE HOMES:
#   - `geom-core/src/dual.rs` and `geom-core/src/lib.rs`: the type, its
#     aliases and their re-export;
#   - `editor-core/src/stackup.rs`: the E4/E5 driver, which evaluates at
#     `Dual64` through `evaluate_recorded` only;
#   - `editor-core/src/analysis.rs`: the lane environment's binding of a
#     dual's tangent (`Dual::constant`, `Dual::variable`), read by an
#     evaluation the service runs.
#   - `geom-core/src/linalg/unit_vec2.rs`: the plane witness's crossing
#     into `Dual<T>` (`PlaneUnitTarget`), a stored `f64` unit as a
#     constant jet (`Dual::new(x, 0)`); a value a fixture door lifts,
#     which reaches no topo door by itself.
#   - `verbs/src/mono_anchors.rs`: the verb doors instantiated at
#     `Dual<f64>` so that editor-core's record-bound callers link verbs'
#     copy; a `#[used]` table of function pointers nothing calls.
#   - `geom-brep/src/growth/moved.rs`: the first order of a path's bend
#     over a cell of a blend's growth, a bound read off closed forms of a
#     centre and a size. The dual is private to the file, which reaches no
#     door of topo's or sweep's.
#
# KNOWN GAPS, stated rather than hidden:
#   1. TEST CODE IS NOT READ: `#[cfg(test)]` items, `crates/*/tests/`,
#      and every path `lib.sh` resolves as a test-only mount. A test may
#      call topo at a dual directly, and many do.
#   2. A MACRO is read as written, never as expanded: a `macro_rules!`
#      body that writes a dual's name, or an instantiation built from
#      `concat!`-style tokens, is not seen.
#   3. A TYPE ALIAS DEFINED IN A HOME under another name and used
#      elsewhere (`pub type D = Dual64;` in `stackup.rs`, `D` outside) is
#      read only where it is defined.
#   4. A GENERIC caller instantiated at a dual through its parameter is
#      not an instantiation here: `evaluate_recorded`'s `T: BoundToRecord`
#      is the point, and a generic `T: EvalScalar` fn that a home calls at
#      `Dual64` is reached through the home.
#   5. `include!` is not followed.
#   6. Where an impl for a dual ENDS: the view holds no braces, so it runs
#      to the file's next `impl` or `trait`. A free fn after it is read as
#      its own, which only matters where that fn writes `Self`, and none
#      can.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

DUAL_SUBJECT='the dual instantiation homes: the type, the bound E4/E5 driver, the lane environment, the plane witness crossing, the verb door anchor table, the first order of a growth'
DUAL_HOMES=(
  crates/geom-core/src/dual.rs
  crates/geom-core/src/lib.rs
  crates/editor-core/src/stackup.rs
  crates/editor-core/src/analysis.rs
  crates/geom-core/src/linalg/unit_vec2.rs
  crates/verbs/src/mono_anchors.rs
  crates/geom-brep/src/growth/moved.rs
)

# The files whose impls for a dual build one as `Self`:
#   - `geom-brep/src/curve_face/store.rs`: a root held still to read its
#     equation's own rate there, then given the tangent that solves it;
#   - `geom/src/curves/one_foot.rs`: a foot and a searched root, the same;
#   - `editor-core/src/eval/mod.rs`: the solve's angle and its exact
#     coordinates, a value read more closely beside the tangent that the
#     dual's own reading gave.
DUAL_SELF_SUBJECT='the files whose impls for a dual build one as Self'
DUAL_SELF_HOMES=(
  crates/editor-core/src/eval/mod.rs
  crates/geom-brep/src/curve_face/store.rs
  crates/geom/src/curves/one_foot.rs
)

DUAL_NEEDLE='(^|[^A-Za-z0-9_])(Dual64|DualInterval|DualProbe|Dual[[:space:]]*(::)?[[:space:]]*<[[:space:]]*[A-Za-z_][A-Za-z0-9_:]{1,}|Dual[[:space:]]*\{|Dual[[:space:]]*::[[:space:]]*[a-z_]|(Dual|Dual64|DualInterval)[[:space:]]+as[[:space:]])'

# Each dual built as `Self` in an impl for one, `FILE:LINE: text`, over
# the statement view on stdin.
dual_self_sites() {
  gate_record_awk '
    {
      if (!gate_record_split($0)) next
      t = GR_TEXT
      if (GR_FILE != file) { file = GR_FILE; under = 0 }
      if (t ~ /^[ \t]*(unsafe[ \t]+)?impl([ \t]|<)/) under = (t ~ /[ \t]for[ \t]+([A-Za-z_][A-Za-z0-9_]*::)*Dual[ \t]*</ || t ~ /^[ \t]*impl[ \t]*(<.*>)?[ \t]*([A-Za-z_][A-Za-z0-9_]*::)*Dual[ \t]*</)
      if (t ~ /^[ \t]*(pub([ \t]*[(][^)]*[)])?[ \t]+)?trait[ \t]/) under = 0
      # A literal `Self {` ends its record at the brace, as `-> Self {` does.
      if (under && (t ~ /(^|[^A-Za-z0-9_])Self[ \t]*::[ \t]*(still|constant|new|variable)([^A-Za-z0-9_]|$)/ || (t ~ /(^|[^A-Za-z0-9_])Self[ \t]*$/ && t !~ /(->|\[)[ \t]*Self[ \t]*$/))) print GR_FILE ":" GR_LINE ": " t
    }'
}

gate() {
  gate_require_crate_sources
  gate_production_sources
  gate_require_homes "$DUAL_SUBJECT" "${DUAL_HOMES[@]}"
  gate_require_homes "$DUAL_SELF_SUBJECT" "${DUAL_SELF_HOMES[@]}"
  local hits
  hits=$(gate_rust_code --skip-cfg-test --statements "${GATE_PRODUCTION_FILES[@]}" \
    | gate_grep -E "$DUAL_NEEDLE" \
    | gate_grep -vE "$(gate_record_anchor_any "${DUAL_HOMES[@]}")")
  if [ -n "$hits" ]; then
    echo "$hits"
    gate_error "a dual scalar instantiated in production code off the record-bound path — a dual reaches topo's doors only through editor_core::evaluate_recorded; route it there, or add a home here with its reason"
    exit 1
  fi
  local selfs home
  selfs=$(gate_rust_code --skip-cfg-test --statements "${GATE_PRODUCTION_FILES[@]}" | dual_self_sites)
  hits=$(printf '%s\n' "$selfs" \
    | gate_grep -vE "$(gate_record_anchor_any "${DUAL_HOMES[@]}" "${DUAL_SELF_HOMES[@]}")|^$")
  if [ -n "$hits" ]; then
    echo "$hits"
    gate_error "a dual built as Self in an impl for Dual, in a file DUAL_SELF_HOMES does not name — a dual held still claims that its number moves with nothing. Say at the site why its tangent is what it is, and add the file here with that reason"
    exit 1
  fi
  for home in "${DUAL_SELF_HOMES[@]}"; do
    case $'\n'"$selfs" in
      *$'\n'"$home":*) ;;
      *) gate_error "DUAL_SELF_HOMES names $home, whose impls build no dual as Self — take it off the list"; exit 1 ;;
    esac
  done
  gate_ok "no dual scalar instantiated in production code outside the record-bound homes"
}

# Each home carries an instantiation it is exempted FOR, so the clean
# case reds the moment one of them stops being covered.
gate_plant_clean() {
  gate_plant_clean_sources "$1"
  local home
  for home in "${DUAL_HOMES[@]}"; do
    mkdir -p "$1/${home%/*}"
    printf 'pub type D = geom_core::Dual64;\n' > "$1/$home"
  done
  for home in "${DUAL_SELF_HOMES[@]}"; do
    mkdir -p "$1/${home%/*}"
    printf 'impl<T, D> Q for Dual<T, D> {\n    fn q(v: T) -> Self {\n        Self::still(v)\n    }\n}\n' > "$1/$home"
  done
}

planted() {
  mkdir -p "$1/crates/planted/src"
  printf '%s\n' "$2" > "$1/crates/planted/src/lib.rs"
}
plant_alias() { planted "$1" 'pub fn f(x: geom_core::Dual64) -> geom_core::Dual64 { x }'; }
plant_interval_alias() { planted "$1" 'pub fn f(_x: DualInterval) {}'; }
plant_turbofish() { planted "$1" 'pub fn f() { topo::boolean::<geom_core::Dual::<f64>>(); }'; }
plant_angle_arg() { planted "$1" 'pub fn f(_b: topo::Body<Dual<f64>>) {}'; }
plant_literal() { planted "$1" 'pub fn f() -> Dual<f64> { Dual { value: 1.0, deriv: 0.0 } }'; }
plant_assoc() { planted "$1" 'pub fn f() { let _ = geom_core::Dual::variable(1.0); }'; }
plant_rename() { planted "$1" 'use geom_core::Dual as D;'; }
plant_wrapped() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn f(\n'
    printf '    body: topo::Body<\n'
    printf '        geom_core::Dual64,\n'
    printf '    >,\n'
    printf ') {}\n'
  } > "$1/crates/planted/src/lib.rs"
}
plant_self_still() { planted "$1" 'impl<T, D> Q for geom_core::Dual<T, D> { fn q(v: T) -> Self { Self::still(v) } }'; }
plant_self_point_free() { planted "$1" 'impl<T> Q for Dual<T> { fn q(v: [T; 2]) -> [Self; 2] { v.map(Self::constant) } }'; }
plant_self_literal() { planted "$1" 'impl<T> Q for Dual<T> { fn q(v: T) -> Self { Self { value: v, deriv: zero() } } }'; }
plant_self_home_idle() { printf 'pub fn f() {}\n' > "$1/${DUAL_SELF_HOMES[0]}"; }
plant_after_block_comment() { planted "$1" 'pub fn f(/* why */ _x: Dual64) {}'; }

plant_near_misses() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '//! `Dual64` is the dual scalar, `Dual<f64>` its spelling.\n'
    printf '/// Never write `Dual { value, deriv }` outside a home.\n'
    printf '/* nor Dual::variable(x) in a block comment */\n'
    printf 'pub const WHY: &str = "Dual64";\n'
    printf 'pub trait Dualism {}\n'
    printf 'impl<T: Copy> Lift for Dual<T> {}\n'
    printf 'pub fn g<B: Copy>(_x: Dual<B>) {}\n'
    printf 'impl<T: Real> Q for Dual<T> { fn q(self) -> Self { self + Self::zero() } fn r(v: [Self; 2]) -> [Self; 2] { v } }\n'
    printf 'impl<T> Q for P<T> { fn q(v: T) -> Self { Self::new(v) } }\n'
    printf '#[cfg(test)]\n'
    printf 'mod tests {\n'
    printf '    fn at_a_dual() { let _ = topo::boolean::<geom_core::Dual64>(); }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="a dual scalar instantiated in production code off the record-bound path"
  gate_selftest_clean
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_alias
  gate_selftest_case "$want" plant_interval_alias
  gate_selftest_case "$want" plant_turbofish
  gate_selftest_case "$want" plant_angle_arg
  gate_selftest_case "$want" plant_literal
  gate_selftest_case "$want" plant_assoc
  gate_selftest_case "$want" plant_rename
  gate_selftest_case "$want" plant_wrapped
  gate_selftest_case "$want" plant_after_block_comment
  local self_want="a dual built as Self in an impl for Dual"
  gate_selftest_case "$self_want" plant_self_still
  gate_selftest_case "$self_want" plant_self_point_free
  gate_selftest_case "$self_want" plant_self_literal
  gate_selftest_case "whose impls build no dual as Self" plant_self_home_idle
  gate_selftest_passes "prose, doc and block comments, a string literal, a longer name, a generic Dual<T> impl and fn, an impl for a dual that builds none, an impl for another type that builds itself, and a dual in a #[cfg(test)] module" plant_near_misses
  gate_selftest_homes --narrowed --subject "$DUAL_SUBJECT" "${DUAL_HOMES[@]}"
  gate_selftest_homes --narrowed --subject "$DUAL_SELF_SUBJECT" "${DUAL_SELF_HOMES[@]}"
  gate_selftest_test_module_homes "$want" plant_alias_line
  printf '%s selftest OK: passes a clean fixture carrying every home and the near misses (comments, strings, Dualism, generic Dual<T>, a test module); fires on each alias, a turbofish, a type argument, a struct literal, an associated path, a rename, a rustfmt-wrapped argument and one behind a block comment, and on a dual built as Self (called, point-free, a literal) off its list and a listed file that builds none; and stays RED, with a diagnosis, when grep cannot run\n' "$(gate_name)"
}

# The resolver's own cases (`lib.sh`) append the breach to a file.
plant_alias_line() { printf 'pub fn f(_x: geom_core::Dual64) {}\n' >> "$1"; }

gate_parse_args "$@"
gate_main
