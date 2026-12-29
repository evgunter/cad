---
id: a-finding-that-comes-in-moves-the-checks-window-under-the-pointer
kind: issue
title: A finding that comes in late pushes the rows of the Checks window down under a resting pointer
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## What a person sees

The Checks window lists the most severe findings first, then check by check, and a check's own in the
order of the document (`frame::check_rows_after`, `crates/viewer/src/frame.rs`; the document's order is
`DoorJob::findings`, `crates/editor-core/src/checks.rs`). A coincidence whose proof takes seconds comes
in after the others, and takes its place in that order, so every row under it moves down by its height.
A pointer resting on a row, about to press an act, is then on another one.

Before kept proofs, every row of the coincidence check left on each edit and came back with the proof,
so more moved and more often. What is left is a row set that the edit makes the door prove again, above
one that stands.

Read off the code, and not driven.

## What would cure it

The Properties pane holds the row under a resting pointer (`crates/viewer/src/pane/hold.rs`), but that
hold is written for one pane: its state has one key, and it reads what that pane edits. The Checks window
would draw each finding as a block of a hold of its own, so the hold first has to be given a key.

## Read 2026-12-26 (nothing run)

- The hold's state is one egui id, `HOLD = "properties_hold"`, read by `id()`
  in `pane/hold.rs` with no argument, so a second pane drawn in the same frame
  would share it. `reserved` and `block` take no key either.
- What `settle` compares is `&Edited` (`tools::Edited`), what the Properties
  pane edits. The Checks window would need a value of its own for "the same set
  of rows". `judge`, the second press of a double click, belongs to the same
  state.
