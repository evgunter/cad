---
id: whether-a-formula-is-a-literal-is-decided-in-several-places
kind: issue
title: viewer: whether a slot's formula is a literal or driven is decided in three or four places
status: open
opened: 2026-12-04
priority: P3
cost: E
---


Found by the review of PR 8193 (`mate-value-equation`), style lane.

## Finding

The test "does an expression drive this value, or is it a literal" has several spellings in the viewer:

- `props::slot_equation` (`crates/viewer/src/props.rs`, near :1406), which uses `computed()` and has the PerMember arm;
- `props::formula_equation` (near :1453), which repeats `slot_equation`'s computed/literal split in its own if/else;
- `sketch.rs` near :592, which uses `formula.literal_value().is_some()`;
- `props::Definition::driving`, which uses `SlotDriver::of` and has no PerMember arm.

If one of them changes, the others drift: a value one pane says is driven, another pane shows as a literal.

## Done when

There is one classifier, and every site above calls it. Any site that legitimately needs a different test says why.

**PR 8193's fix pass (2026-12-04)** merged the first two spellings: `slot_equation` and `formula_equation` both call `props::value_equation` now. `sketch.rs`'s `literal_value().is_some()` and `Definition::driving` remain.
