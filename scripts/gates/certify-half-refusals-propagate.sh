#!/usr/bin/env bash
# certify-half-refusals-propagate.sh — every production call of the
# scalar's certify bridge, `Real::certified`, ends in `?`.
# ONE home; ci.yml's `lint` job runs every gate in this directory.
#
# THE RULE (`crates/geom-core/README.md`, DL5.3): "The refusal of a
# certify half is a finding: construction propagates it and never
# branches on it." A dual's call runs nothing and always succeeds, so
# code that branched on the refusal would build at a dual what its base
# build did not. The rule is about what the caller does with the
# `Result`; the type cannot say it, so this reads the spelling.
#
# WHAT IS READ AS A CALL, over `lib.sh`'s code view of production code
# (`--skip-cfg-test`; comments and string literals are blanked), a file
# at a time so a call rustfmt wrapped is one text
# (`certify_half_refusals.py`): `certified` named on a scalar, which is
#   - a one-letter type parameter (`T::certified`), or `Self` (a
#     trait's default method),
#   - a qualified path that ends in `>` (`<T as Real>::certified`,
#     `Sym<T>::certified`),
#   - `Real::certified`, or a scalar by name (`f64`, `Interval`,
#     `Probe`, `Dual64`, `DualInterval`),
# with at least one argument, a turbofish between the name and the
# arguments read through (`T::certified::<H>(h)`). A call with none is a
# lane's constructor (`FittedLane::<T>::certified()`), which shares the
# name.
#
# WHAT PASSES: the call's closing parenthesis followed by `?`, with any
# number of `.map_err(…)` between them (the refusal re-worded on its way
# out). Anything else is red: a `match`, an `if let`, `.is_ok()`,
# `.ok()`, a `let` that keeps the `Result`, a bare tail expression, and
# the method named without being called (`.map(T::certified)`). Red too,
# though the call ends in `?`:
#   - a `?` INSIDE A CLOSURE'S BODY (`(|| { T::certified(h)?; Ok(()) })()`):
#     the refusal is then the closure's result, and the code round the
#     closure branches on it out of this reader's sight;
#   - a `map_err` whose closure is a BLOCK (`.map_err(|e| { …; e })?`): a
#     block runs statements only on a refusal. A closure that is one
#     expression (a constructor, a path) passes.
#
# THE HOME: `geom-core/src/sym.rs`, where the symbolic tier's impl hands
# the half to the scalar under it and returns that scalar's answer. It
# is the bridge, not a caller of it.
#
# KNOWN GAPS, stated rather than hidden:
#   1. A HELPER'S CALLER IS NOT READ. A function that propagates with
#      `?` returns the refusal to a caller that may branch on it; the
#      rule binds that caller too and this gate does not see it. What
#      the rule allows such a caller: A REPORTING PASS MAY COLLECT A
#      HALF'S REFUSAL INTO ITS FINDINGS; NOTHING MAY BE BUILT, CHOSEN OR
#      SKIPPED ON IT. The tier-3 pass does the first (`pcurve_pass`
#      pushes `row_at_rest`'s refusal onto its findings and goes on to
#      the next row as it would have); a door that builds is not a
#      reporting pass, and a wrapper like `row_at_rest` is no way round
#      this gate for it.
#   2. A TYPE PARAMETER OF MORE THAN ONE LETTER (`Scalar::certified`),
#      a `use`-renamed path, a call through a macro's expansion, and a
#      method spelling through an extension trait (`h.certified_at::<T>()`
#      wrapping the bridge) are not read as calls.
#   6. A SINGLE-EXPRESSION `map_err` CLOSURE THAT CALLS A FUNCTION
#      (`.map_err(|e| note(e))?`) passes, and what the function does on
#      a refusal is not read.
#   7. A closure is told by its header where an expression starts; one
#      built by a macro, or a `?` inside an `async` block or a nested
#      `fn`, is not read as inside one.
#   3. TEST CODE IS NOT READ: a test may hold the `Result` to assert on.
#   4. A one-argument function of another type named `certified` and
#      spelled on a path ending in `>` would be read as a call. None
#      exists today (`spline::range`'s is spelled on its type's name).
#   5. `include!` is not followed.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

READER="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/certify_half_refusals.py"
BRIDGE_SUBJECT="the symbolic tier's forwarding of a certify half to the scalar under it"
BRIDGE_HOMES=(
  crates/geom-core/src/sym.rs
)

gate() {
  gate_require_crate_sources
  gate_production_sources
  gate_require_homes "$BRIDGE_SUBJECT" "${BRIDGE_HOMES[@]}"
  local report
  if ! report=$(gate_rust_code --skip-cfg-test "${GATE_PRODUCTION_FILES[@]}" \
    | gate_grep -vE "$(gate_record_anchor_any "${BRIDGE_HOMES[@]}")" \
    | python3 "$READER"); then
    gate_error "$(gate_name): the reader failed under $PWD (its own message is above, if it had one) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if ! grep -q '^TOTAL [0-9]' <<<"$report"; then
    gate_error "$(gate_name): the reader exited without its TOTAL line — it did not finish, which is not a pass"
    exit 1
  fi
  if grep -q '^MALFORMED ' <<<"$report"; then
    grep '^MALFORMED ' <<<"$report"
    gate_error "$(gate_name): a record of the code view is not \`path:line:text\` (above) — the gate could not read its subject, which is not a pass"
    exit 1
  fi
  if grep -q '^HIT ' <<<"$report"; then
    grep '^HIT ' <<<"$report"
    gate_error "a certify half's refusal is not propagated (above): every call of Real::certified ends in \`?\` (geom-core README, DL5.3) — a dual's call always succeeds, so a branch on the refusal builds there what the base build did not"
    exit 1
  fi
  local total
  total=$(sed -n 's/^TOTAL //p' <<<"$report")
  gate_ok "each of the $total production call(s) of Real::certified ends in \`?\`"
}

# The home carries the forwarding it is exempted for, so the clean case
# reds the moment the home stops being covered.
gate_plant_clean() {
  gate_plant_clean_sources "$1"
  local home
  for home in "${BRIDGE_HOMES[@]}"; do
    mkdir -p "$1/${home%/*}"
    printf 'fn certified<D>(half: D) -> R { T::certified(UnderTheTier(half)) }\n' > "$1/$home"
  done
}

planted() {
  mkdir -p "$1/crates/planted/src"
  printf '%s\n' "$2" > "$1/crates/planted/src/lib.rs"
}
plant_match() { planted "$1" 'pub fn f<T: Real>(h: H) -> u8 { match T::certified(h) { Ok(_) => 1, Err(_) => 2 } }'; }
plant_is_ok() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { T::certified(h).is_ok() }'; }
plant_kept() { planted "$1" 'pub fn f<T: Real>(h: H) { let got = T::certified(h); drop(got); }'; }
plant_tail() { planted "$1" 'pub fn f<T: Real>(h: H) -> Result<T::Carries<u8>, E> { T::certified(h) }'; }
plant_ok() { planted "$1" 'pub fn f<T: Real>(h: H) -> Option<T::Carries<u8>> { T::certified(h).ok() }'; }
plant_ufcs() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { <T as Real>::certified(h).is_err() }'; }
plant_trait_path() { planted "$1" 'pub fn f(h: H) -> bool { Real::certified(h).is_err() }'; }
plant_concrete() { planted "$1" 'pub fn f(h: H) -> bool { f64::certified(h).is_err() }'; }
plant_tier() { planted "$1" 'pub fn f(h: H) -> bool { Sym::<f64>::certified(h).is_err() }'; }
plant_value() { planted "$1" 'pub fn f<T: Real>(h: Option<H>) -> bool { h.map(T::certified).is_some() }'; }
plant_reworded_then_matched() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { T::certified(h).map_err(|e| wrap(e)).is_err() }'; }
plant_wrapped() {
  mkdir -p "$1/crates/planted/src"
  {
    printf 'pub fn f<T: Real>(row: &Row<T>) -> bool {\n'
    printf '    T::certified(Half {\n'
    printf '        row,\n'
    printf '        band: band(),\n'
    printf '    })\n'
    printf '    .is_ok()\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}
plant_self() { planted "$1" 'pub trait X: Real { fn f(h: H) -> bool { Self::certified(h).is_err() } }'; }
plant_closure_round_the_question_mark() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { (|| { T::certified(h)?; Ok::<(), E>(()) })().is_err() }'; }
plant_matched_move_closure() { planted "$1" 'pub fn f<T: Real>(h: H) -> u8 { match (move || -> Result<(), E> { T::certified(h)?; Ok(()) })() { Ok(()) => 1, Err(_) => 2 } }'; }
plant_expression_closure() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { let run = || Ok::<_, E>(T::certified(h)?); run().is_ok() }'; }
plant_block_map_err() { planted "$1" 'pub fn f<T: Real>(h: H, n: &mut u8) -> Result<(), E> { T::certified(h).map_err(|e| { *n += 1; e })?; Ok(()) }'; }
plant_turbofish_branch() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { T::certified::<H>(h).is_err() }'; }
plant_after_block_comment() { planted "$1" 'pub fn f<T: Real>(h: H) -> bool { T::certified(h) /* ? */ .is_ok() }'; }

plant_near_misses() {
  mkdir -p "$1/crates/planted/src"
  {
    printf '//! `T::certified(half)` is the bridge; never `match T::certified(half)`.\n'
    printf 'pub const WHY: &str = "T::certified(h).is_ok()";\n'
    printf 'pub fn a<T: Real>(h: H) -> Result<(), E> { T::certified(h)?; Ok(()) }\n'
    printf 'pub fn b<T: Real>(h: H) -> Result<(), E> {\n'
    printf '    T::certified(Half {\n'
    printf '        row: h,\n'
    printf '    })\n'
    printf '    .map_err(|error| E::Certify { error })?;\n'
    printf '    Ok(())\n'
    printf '}\n'
    printf 'pub fn c<T: Real>(h: H) -> Result<T::Carries<u8>, E> { Ok(<T as Real>::certified(h)?) }\n'
    printf 'pub fn lane<T: Certifies>() -> Lane<T> { Lane::<T>::certified() }\n'
    printf 'pub fn d<T: Real>(h: H) -> Result<(), E> { T::certified::<H>(h)?; Ok(()) }\n'
    printf 'pub trait X: Real { fn e(h: H) -> Result<(), E> { Self::certified(h).map_err(E::Certify)?; Ok(()) } }\n'
    printf 'pub fn g<T: Real>(h: H, a: bool, b: bool) -> Result<bool, E> { let both = a || b; match both { true | false => { T::certified(h)?; } } Ok(both) }\n'
    printf 'pub fn other(x: Interval) -> Option<Range> { Range::certified(x) }\n'
    printf 'pub fn method(g: &Geom) -> bool { g.certified(1).is_some() }\n'
    printf '#[cfg(test)]\n'
    printf 'mod tests {\n'
    printf '    fn holds() { assert_eq!(f64::certified(Half), Ok(7)); }\n'
    printf '}\n'
  } > "$1/crates/planted/src/lib.rs"
}

gate_selftest() {
  local want="a certify half's refusal is not propagated"
  gate_selftest_clean
  gate_selftest_without_tool python3 "the reader failed"
  gate_selftest_without_tool grep "it is grep saying it could not search"
  gate_selftest_case "$want" plant_match
  gate_selftest_case "$want" plant_is_ok
  gate_selftest_case "$want" plant_kept
  gate_selftest_case "$want" plant_tail
  gate_selftest_case "$want" plant_ok
  gate_selftest_case "$want" plant_ufcs
  gate_selftest_case "$want" plant_trait_path
  gate_selftest_case "$want" plant_concrete
  gate_selftest_case "$want" plant_tier
  gate_selftest_case --also "named without being called" "$want" plant_value
  gate_selftest_case "$want" plant_reworded_then_matched
  gate_selftest_case "$want" plant_wrapped
  gate_selftest_case "$want" plant_after_block_comment
  gate_selftest_case "$want" plant_self
  gate_selftest_case --also "inside a closure" "$want" plant_closure_round_the_question_mark
  gate_selftest_case --also "inside a closure" "$want" plant_matched_move_closure
  gate_selftest_case --also "inside a closure" "$want" plant_expression_closure
  gate_selftest_case --also "closure is a block" "$want" plant_block_map_err
  gate_selftest_case --also "does not end in" "$want" plant_turbofish_branch
  gate_selftest_passes "prose and a string literal, a call ending in ?, a wrapped call re-worded by map_err then ?, a qualified call ending in ?, a lane's constructor, a turbofish call ending in ?, Self ending in ?, a logical or and an or-pattern before a call, another type's certified on its own name, a method, and a call held in a #[cfg(test)] module" plant_near_misses
  gate_selftest_homes --narrowed --subject "$BRIDGE_SUBJECT" "${BRIDGE_HOMES[@]}"
  gate_selftest_test_module_homes "$want" plant_breach_line
  printf '%s selftest OK: passes a clean fixture carrying its home and the near misses (comments, a string, calls ending in ?, map_err then ?, a lane constructor, another type, a method, a test module); fires on a match, .is_ok(), a kept Result, a bare tail, .ok(), a qualified call, the trait path, a concrete scalar, the tier, the method as a value, map_err then a branch, a rustfmt-wrapped call, a ? in a block comment, Self in a default method, a ? inside a closure (called, matched, expression-bodied), a block-bodied map_err closure and a turbofish call that branches; and stays RED, with a diagnosis, when python3 or grep cannot run\n' "$(gate_name)"
}

# The resolver's own cases (`lib.sh`) append the breach to a file.
plant_breach_line() { printf 'pub fn f<T: Real>(h: H) -> bool { T::certified(h).is_ok() }\n' >> "$1"; }

gate_parse_args "$@"
gate_main
