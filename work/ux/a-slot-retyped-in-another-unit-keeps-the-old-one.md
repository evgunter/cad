---
id: a-slot-retyped-in-another-unit-keeps-the-old-one
kind: issue
title: The same size typed into a slot in another unit is dropped, where a variable's field takes the new unit
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Read from the code and not run.

`0.5 cm` typed into a slot's field that stands at `5 mm` writes nothing: the
slot keeps `mm` and nothing is said. The same text over a named variable moves
its notation, on purpose.

- `DocSession::set_slot_expression` (`crates/viewer/src/session.rs:4385`) hands
  the parsed text to `commit_written`, which drops an edit that
  `DocSession::writes_nothing` (`session.rs:7199`) says changes nothing.
- For `SetParam` and `SetStructuralParam` that rule compares two `Formula`s with
  `==`. A formula's equality leaves its display unit out
  (`impl PartialEq for Quantity`, `crates/editor-core/src/expr.rs:585`;
  `display_units_never_enter_expression_identity` in
  `crates/editor-core/tests/switch_display_units.rs` pins it), so a change of
  unit alone reads as no change.
- `DocSession::variable_text_edits` writes the unit as an edit of its own
  beside the value. The comment on `set_variable_text` gives the case:
  "`0.05 m` over `50 mm` moves the notation and not the value"
  (`session.rs:4463`).

`crates/viewer/README.md:167` says that a value that you wrote is shown in the
unit that you wrote.

A fix makes `writes_nothing` compare the written units of a slot's formula as
well. Check a lone `0`, which is a constant and has no unit of its own, and a
formula with literals inside it (`w + 5 mm` retyped as `w + 0.5 cm`), whose
units `Formula::display_unit` may not reach. The rows to keep green are
`re_typing_a_literal_slots_own_source_is_not_an_edit` and
`re_typing_a_driven_slots_source_respaced_is_not_an_edit`
(`crates/viewer/src/widgets.rs`).
