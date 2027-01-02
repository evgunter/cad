---
id: a-sketchs-drawing-is-keyed-by-variable-and-typing-a-number-makes-a-new-one
kind: issue
title: A sketch's drawing is to be keyed by variable, and typing a number into a field makes a new variable
status: open
opened: 2026-12-29
priority: P2
cost: E
---

W1 (`crates/editor-core/README.md`) keeps the drawing "typed and keyed by variable". A number typed into a field mints a new variable
(`crates/viewer/src/props.rs`, `slot_typed_edit`: "the display unit the new variable REMEMBERS"). By reading, so a value that the
profile reads has no entry in the drawing once it is retyped, and the way from the drawing's values to today's has no start for it.
Found while a selection's witness was designed, which keys by the slot that read the value (names README, N2).

## Done when

W1 says what a retyped value's entry is, and keeps it: by slot, or by a rule that carries the entry over.
