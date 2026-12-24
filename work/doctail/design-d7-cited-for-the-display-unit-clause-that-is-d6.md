---
id: design-d7-cited-for-the-display-unit-clause-that-is-d6
kind: issue
title: two code comments cite D7 for the display-unit rule that DESIGN.md puts in D6
status: open
opened: 2026-09-16
priority: P4
cost: C
---

DESIGN D6 says a stored literal always names its notation, "presentation
metadata excluded from expression identity, keys and evaluation". D7 is
"Import is adoption, not admission" and says nothing about notation. Two code
sites still cite D7 for D6's rule (the others were corrected or went):

- `crates/editor-core/src/expr.rs`, about line 751: the unit index "never
  enters a formula's identity, keys or `Formula::literal_bits` (D7)";
- `crates/editor-core/src/eval/mod.rs`, about line 8591: "display units never
  enter it (D7)".

`crates/editor-core/src/program.rs`, about line 552, says it beside the
replay-identity use of the same number, so read it in the same pass.

**Not this row's:** a bare `D7` for bit-exact replay identity (`mate.rs`,
`distribution.rs`, `expr.rs`), and "spec D7" for a milestone spec's own clause
(`diff.rs`, `meta/mod.rs`). The first is unqualified and could say "spec D7"
too.
