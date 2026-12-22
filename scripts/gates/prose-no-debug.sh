#!/usr/bin/env bash
# prose-no-debug.sh — no renderer formats with `Debug`. ONE home;
# ci.yml's `lint` job runs every gate in this directory.
#
# THE HAZARD. `pncad-py`'s `typed_err` asserts on every raise, live
# under release, that the message reads as prose
# (`crate::errors::reads_as_prose`, which rejects the field-brace
# fingerprint `" { "`). A kernel refusal whose sentence formats a
# struct-shaped payload with `Debug` therefore does not degrade: it
# panics the binding at the arm meant to refuse. Whether a payload's
# `Debug` is brace-shaped is a property of its type one level down, so
# this gate does not ask it: no renderer formats with `Debug` at all,
# with no exceptions (PR 9505, Ev approved).
#
# THE RULE. Each kind of payload has a prose `Display`, written once
# (`geom_core::prose`'s module docs list them): an arena key its type's
# `Display` (`geom_brep::keys::write_key`), a quoted string or char
# `geom_core::prose::Quoted`, a unit enum its own `Display`, a list
# `geom_core::prose::List`, an `f64` `geom_core::Readable`, a generic
# scalar `geom_core::prose::computed`.
#
# WHAT IS READ (`prose_no_debug.py`, whose header is the reading): every
# `.rs` file under a `src` directory, `target` and hidden directories
# out, test code included.
#   1. In every renderer body — an `impl … Display for …`, an
#      `impl … Say for …`, and every method of an inherent impl that
#      takes `self` and a `Formatter` — a `{…:?}` placeholder in a string
#      literal (`{:?}`, `{x:?}`, `{:#?}`, `{0:>8?}`), and a call to
#      `Debug::fmt` (`fmt::Debug::fmt(..)`, `<T as Debug>::fmt`).
#   2. In `crates/pncad-py/src`, every `typed_err(` call whose message
#      (its third argument, or the initializer of the nearest `let`
#      before the call that binds the name it is) holds a `{…:?}`.
#
# BLIND SPOTS. A sentence trait under another name, a free function
# writing into a `Formatter`, a renderer that hands its payload to a
# helper that formats with `Debug` (a `format!("{x:?}")` in a free
# function called from a `Display`), a format string built at run time
# or held in a `const`, and `macro_rules!` and `include!` text, which
# the lexer does not expand. A `Debug` reached through `{}` on a type
# whose `Display` itself calls `Debug` is read at that `Display`.
set -euo pipefail
# shellcheck source=scripts/gates/lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

READER="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/prose_no_debug.py"

gate() {
  gate_require_crate_sources
  local report status=0
  report=$(python3 -I "$READER") || status=$?
  [ "$status" -eq 0 ] || gate_reader_died_refusal "the reader (prose_no_debug.py)" "$status" "What it did not read is unknown."
  local read
  read=$(sed -n 's/^READ //p' <<<"$report")
  if [ -z "$read" ] || [ "${read%% *}" -eq 0 ]; then
    gate_error "$(gate_name): the reader read no source file under $PWD — the gate scanned nothing, which is not a pass"
    exit 1
  fi
  local failed=0
  if grep -qP '^\S+\trenderer\t' <<<"$report"; then
    grep -P '^\S+\trenderer\t' <<<"$report"
    gate_error "a renderer formats with Debug (above) — give the payload a prose Display and format it with {}: an arena key its type's Display, a string or char geom_core::prose::Quoted, a unit enum a Display of its own, a list geom_core::prose::List, an f64 geom_core::Readable, a generic scalar geom_core::prose::computed. There are no exceptions"
    failed=1
  fi
  if grep -qP '^\S+\traise\t' <<<"$report"; then
    grep -P '^\S+\traise\t' <<<"$report"
    gate_error "a pncad-py raise site composes a Debug rendering into its message (above) — the binding's typed_err asserts every message reads as prose; format the payload by its Display"
    failed=1
  fi
  [ "$failed" = 0 ] || exit 1
  gate_ok "no renderer formats with Debug (${read#* } renderer bodies in ${read%% *} files), and no pncad-py raise composes one"
}

plant_display() {
  printf 'pub struct S(u32);\nimpl core::fmt::Display for S {\n    fn fmt(&self, f: &mut core::fmt::Formatter<'"'"'_>) -> core::fmt::Result {\n        %s\n    }\n}\n' "$2" >> "$1/crates/clean/src/lib.rs"
}

plant_named() { plant_display "$1" 'write!(f, "s {s:?}", s = self.0)'; }
plant_positional() { plant_display "$1" 'write!(f, "s {:?}", self.0)'; }
plant_pretty() { plant_display "$1" 'write!(f, "s {0:#?}", self.0)'; }
plant_debug_fmt() { plant_display "$1" 'core::fmt::Debug::fmt(&self.0, f)'; }
plant_prose() { plant_display "$1" 'write!(f, "s {} {{:?}}", self.0)'; }

plant_say() {
  printf 'pub struct S(u32);\nimpl<T> Say for S where T: Copy {\n    fn say(&self, f: &mut core::fmt::Formatter<'"'"'_>, by: &T) -> core::fmt::Result {\n        write!(f, "{:?}", self.0)\n    }\n}\n' >> "$1/crates/clean/src/lib.rs"
}

plant_inherent() {
  printf 'pub struct S(u32);\nimpl S {\n    fn write(&self, f: &mut core::fmt::Formatter<'"'"'_>) -> core::fmt::Result {\n        write!(f, "{:?}", self.0)\n    }\n}\n' >> "$1/crates/clean/src/lib.rs"
}

# A Debug impl, a free function and a comment are not renderers.
plant_not_renderers() {
  printf 'pub struct S(u32);\nimpl core::fmt::Debug for S {\n    fn fmt(&self, f: &mut core::fmt::Formatter<'"'"'_>) -> core::fmt::Result {\n        write!(f, "{:?}", self.0)\n    }\n}\npub fn g(x: u32) -> String { format!("{x:?}") }\n// impl Display for S { "{:?}" }\n' >> "$1/crates/clean/src/lib.rs"
}

plant_raise() {
  mkdir -p "$1/crates/pncad-py/src"
  printf 'fn r(py: P, x: u32) -> E {\n    let message = format!("bad {x:?}");\n    typed_err(py, "C", message, ())\n}\n' > "$1/crates/pncad-py/src/lib.rs"
}

plant_raise_inline() {
  mkdir -p "$1/crates/pncad-py/src"
  printf 'fn r(py: P, x: u32) -> E {\n    typed_err(py, "C", format!("bad {x:?}"), ())\n}\n' > "$1/crates/pncad-py/src/lib.rs"
}

plant_raise_prose() {
  mkdir -p "$1/crates/pncad-py/src"
  printf 'fn r(py: P, x: u32) -> E {\n    typed_err(py, "C", format!("bad {x}"), ())\n}\n' > "$1/crates/pncad-py/src/lib.rs"
}

gate_selftest() {
  gate_selftest_clean
  gate_selftest_case "a renderer formats with Debug" plant_named
  gate_selftest_case "a renderer formats with Debug" plant_positional
  gate_selftest_case "a renderer formats with Debug" plant_pretty
  gate_selftest_case "a renderer formats with Debug" plant_debug_fmt
  gate_selftest_case "a renderer formats with Debug" plant_say
  gate_selftest_case "a renderer formats with Debug" plant_inherent
  gate_selftest_case "composes a Debug rendering" plant_raise
  gate_selftest_case "composes a Debug rendering" plant_raise_inline
  gate_selftest_passes "a prose Display and an escaped brace" plant_prose
  gate_selftest_passes "a Debug impl, a free function and a comment" plant_not_renderers
  gate_selftest_passes "a prose raise" plant_raise_prose
  printf '%s selftest OK: passes a clean fixture, prose renderers, an escaped brace, a Debug impl, a free function, a comment and a prose raise; fires on a named, positional and pretty Debug placeholder and a Debug::fmt call in a Display, a Say and an inherent Formatter method, and on a pncad-py raise whose message (inline or let-bound) holds one\n' "$(gate_name)"
}

gate_parse_args "$@"
gate_main
