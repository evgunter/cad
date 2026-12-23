#!/usr/bin/env bash
# known-point-fence.sh — the fence on points known on a reach. ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`crates/geom-core/README.md`, "The consumed extent"): a point
# is known on a reach only where what places it shows it lies there. A
# reader cannot make a `geom_brep::KnownPoint` (it is built only in
# `extent.rs`); what the type cannot hold is the geometry a caller hands
# the constructors that place points. `clippy.toml` lists them in
# `disallowed-methods`, so clippy reds a production call that carries no
# `#[expect(clippy::disallowed_methods, …)]` (the census rule's first
# form, scripts/gates/README.md). One lint carries several families of
# hazard, and clippy reads no reason, so this gate holds the two things
# clippy cannot (`known_point_fence.py`):
#
#  1. the list is complete: every `pub fn` of `extent.rs` whose body names
#     `KnownPoint(` or `points_in_span(` is listed, and every listed name
#     is one;
#  2. every production call of a listed constructor outside `extent.rs`
#     sits under an attribute whose reason begins `known-point:`.
#
# A call is read through a turbofish, on the type (`Reach::<T>::of_span(`)
# or on the name (`Reach::of_span::<T>(`), and a
# `use … Reach as R` alias in its file; a call whose owner it cannot read
# (`Self::`, a qualified `<…>::` path) is reported, not passed.
#
# WHAT IT CANNOT SEE: a constructor that places points through another
# private helper than `points_in_span` (none today: `KnownPoint`'s tuple
# constructor is private to `extent.rs`, and a new helper would name it,
# which a `pub fn` calling the helper does not); an alias made by a type
# alias (`type R = Reach;`) or a re-export under another name in another
# file; a reason on an attribute more than one fn header away. Test code places points freely, as clippy's `deny`
# is `cfg_attr(not(test), …)`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
READER="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/known_point_fence.py"
CLIPPY=clippy.toml

gate() {
  gate_require_file "$CLIPPY"
  gate_require_crate_sources
  local report code
  # The test-only modules leave the file set, as `#[cfg(test)]` code
  # inside a file leaves the view: test code places points freely.
  gate_production_sources
  code=$GATE_VIEW_FILE.code
  if ! (gate_rust_code --skip-cfg-test --keep-literals "${GATE_PRODUCTION_FILES[@]}") > "$code"; then
    gate_error "$(gate_name): could not read the sources under $PWD — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if ! report=$(python3 "$READER" "$CLIPPY" < "$code"); then
    if grep -qE '^(UNLISTED|STALE|UNREASONED|UNREAD) ' <<<"$report"; then
      grep -E '^(UNLISTED|STALE|UNREASONED|UNREAD) ' <<<"$report"
      gate_error "the known-point fence does not hold (above): list every point-placing constructor of extent.rs in clippy.toml's disallowed-methods, and give each production call a \`reason = \"known-point: …\"\` saying why its geometry is the reach's own"
    else
      gate_error "$(gate_name): the reader failed under $PWD — the gate could not read its subject, which is not a pass"
    fi
    exit 1
  fi
  gate_ok "the known-point constructors are listed whole and every production call gives a known-point reason ($(sed -n 's/^TOTAL //p' <<<"$report"))"
}

gate_plant_clean() {
  gate_plant_clean_sources "$1"
  mkdir -p "$1/crates/geom-brep/src" "$1/crates/user/src"
  printf 'disallowed-methods = [\n    { path = "geom_brep::extent::Reach::of_span", reason = "r" },\n]\n' > "$1/$CLIPPY"
  printf 'impl Reach {\n    pub fn of_span(c: C) -> Self {\n        let k: Vec<_> = points_in_span(c).collect();\n        Self(k)\n    }\n    pub fn of_cover(c: C) -> Self {\n        Self(Vec::new())\n    }\n}\n' \
    > "$1/crates/geom-brep/src/extent.rs"
  printf 'pub fn f(c: C) -> R {\n    #[expect(\n        clippy::disallowed_methods,\n        reason = "known-point: the edge'"'"'s own carrier"\n    )]\n    let r = geom_brep::Reach::of_span(c);\n    r\n}\n' \
    > "$1/crates/user/src/lib.rs"
}

plant_new_constructor() {
  printf 'impl Reach {\n    pub fn of_points(p: P) -> Self {\n        Self(vec![KnownPoint(p)])\n    }\n}\n' >> "$1/crates/geom-brep/src/extent.rs"
}

plant_other_owner() {
  printf 'impl<T: Real> Token<T> {\n    pub fn mint(p: P) -> Self {\n        Self(KnownPoint(p))\n    }\n}\n' >> "$1/crates/geom-brep/src/extent.rs"
}

plant_namesake_on_another_type() {
  printf 'pub fn k(c: C) -> R {\n    geom_brep::Other::of_span(c)\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_turbofish_call() {
  printf 'pub fn t(c: C) -> R {\n    geom_brep::Reach::<f64>::of_span(c)\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_turbofish_call_with_its_reason() {
  printf 'pub fn t(c: C) -> R {\n    #[expect(clippy::disallowed_methods, reason = "known-point: the edge'"'"'s own carrier")]\n    let r = geom_brep::Reach::<f64>::of_span(c);\n    r\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_alias_call() {
  printf 'use geom_brep::Reach as R;\npub fn a(c: C) -> R {\n    R::of_span(c)\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_unread_owner() {
  printf 'pub fn q(c: C) -> R {\n    <X as Y>::of_span(c)\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_free_fn_after_an_impl() {
  printf 'pub fn loose(p: P) -> K {\n    KnownPoint(p)\n}\n' >> "$1/crates/geom-brep/src/extent.rs"
  printf 'disallowed-methods = [\n    { path = "geom_brep::extent::Reach::of_span", reason = "r" },\n    { path = "geom_brep::extent::Reach::loose", reason = "r" },\n]\n' > "$1/$CLIPPY"
}

plant_stale_entry() {
  printf 'disallowed-methods = [\n    { path = "geom_brep::extent::Reach::of_span", reason = "r" },\n    { path = "geom_brep::extent::Reach::of_gone", reason = "r" },\n]\n' > "$1/$CLIPPY"
}

plant_wrong_reason() {
  printf 'pub fn g(c: C) -> R {\n    #[expect(clippy::disallowed_methods, reason = "because")]\n    let r = geom_brep::Reach::of_span(c);\n    r\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_reason_on_the_fn() {
  printf '#[expect(clippy::disallowed_methods, reason = "known-point: the edge'"'"'s own")]\npub fn h(c: C) -> R {\n    geom_brep::Reach::of_span(c)\n}\n' >> "$1/crates/user/src/lib.rs"
}

plant_test_call() {
  printf '#[cfg(test)]\nmod rows {\n    fn t(c: C) { let _ = geom_brep::Reach::of_span(c); }\n}\n#[cfg(test)]\nmod mounted;\n' >> "$1/crates/user/src/lib.rs"
  printf 'fn u(c: C) { let _ = geom_brep::Reach::of_span(c); }\n' > "$1/crates/user/src/mounted.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_without_tool python3 "the reader failed"
  gate_selftest_passes "a reason on the fn" plant_reason_on_the_fn
  gate_selftest_passes "a call in test code, in a module and in a test-only file" plant_test_call
  gate_selftest_passes "a namesake on another type" plant_namesake_on_another_type
  gate_selftest_case "fence does not hold" plant_new_constructor
  gate_selftest_case "fence does not hold" plant_other_owner
  gate_selftest_case "fence does not hold" plant_stale_entry
  gate_selftest_passes "a call through a turbofish on the type, under its reason" plant_turbofish_call_with_its_reason
  gate_selftest_case --also "UNREASONED" "fence does not hold" plant_turbofish_call
  gate_selftest_case "fence does not hold" plant_alias_call
  gate_selftest_case "fence does not hold" plant_unread_owner
  gate_selftest_case "fence does not hold" plant_free_fn_after_an_impl
  gate_selftest_case "fence does not hold" plant_wrong_reason
  printf '%s selftest OK: passes a clean tree, a reason on the fn, a call in test code (a module, and a file mounted under cfg(test)), a namesake on another type, and a call through a turbofish on the type under its reason; fires on a new point-placing constructor left off the list (on the reach, and on another type of extent.rs), a listed name that places nothing, a call whose reason is for another family, a call through a turbofish with no reason (read, so unreasoned, not unread), through a `use … as` alias, or through an owner it cannot read, and a free fn after an impl block credited to the impl; diagnoses a reader that cannot run\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
