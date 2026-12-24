---
id: a-refusal-naming-a-value-slot-drops-its-axis
kind: issue
title: a refusal naming a placement's value slot says slide/spin value without the axis
status: open
opened: 2026-11-02
priority: P3
cost: M
---


## Finding

Found by `placing-easy-tail`'s sweep for
`instance-value-rows-do-not-say-their-axis`. Properties and the
variable label now name a value row by its freedom
(`Node::slot_label`, `crates/editor-core/src/node.rs`, through
`Coord::value_label`), but every refusal that renders a slot through
`SlotId::label` / `SlotId`'s `Display` still says `slide value` or
`spin value`: the slot's address holds only the constraint id, and those
sentences are composed with no node at hand. The evaluator's
`the expression at slot slide value failed to evaluate`
(`crates/viewer/tests/msolve3_placer_refused.rs`,
`the_mate_row_names_the_direction_and_not_a_dangling_head`'s expectation) is one; the edit
door's slot refusals (`crates/editor-core/src/edit.rs`, the `EditError`
`Display` arms naming `slot.label()`), `range.rs`'s,
`persist/check.rs`'s and the viewer's `session.rs` / `props.rs`
`slot.label()` sentences are the rest of the hit list.

**Done when** a refusal that names a value slot names its freedom
(`slide along z value`), either by carrying the label from where the
node is read or by speaking through a reader that holds the node, and a
row reads it on a placement's slide.

## Sized (2026-11-14, `placing/p3-editor-batch`)

Stopped on cost, not built. A grep for the shape (`{slot}`,
`{slot:…}` and `slot.label()` outside doc comments) finds about 60
render sites in 16 files across `editor-core` and `viewer`: `edit.rs`
21, `eval/mod.rs` 7, `persist/check.rs` 4, `viewer/src/pane/profile.rs`
4, `range.rs` 3, `node.rs` 3, `props.rs` 3, and one or two each in
`eval/wire.rs`, `program.rs`, `pose.rs`, `refactor.rs`, `app.rs`,
`drafts.rs`, `session.rs`, `session/refuse.rs` and `sketch.rs`. About
80 error fields hold a bare `SlotId` (`slot: SlotId,`), 31 of them
in `edit.rs` alone. Most of those sentences are composed with no node
at hand, so either route the row names means changing those
vocabularies: carry a spoken slot, the way `SpokenNode` carries a
node's label, or respeak through a reader that holds the document.
That is cost M at least, not E. The choice between the two routes is
a vocabulary choice for the errors of both crates, so it wants a
ruling before it is built.

## Most of it said now (2026-12-23, `ux/easy-said`)

The route taken for a loft's height
(`work/ux/a-refusal-calls-a-lofts-height-section-2-slide.md`) is the
speaker's: a refusal is said by a speaker that holds the document, and
`Speaker::slot` (`crates/editor-core/src/spoken.rs`) asks the node there
for `Node::slot_label`. It answers a placement's value the same way, so
`the_mate_row_names_the_direction_and_not_a_dangling_head`
(`crates/viewer/tests/msolve3_placer_refused.rs`) now reads
`slot slide along x value`, with no error field changed. Said so: the
evaluator's failed expression, the edit door's refusals that hold the
node, the range door's, and the viewer's refused unit change.

What still says the address:

- `EditError::SlotDimensionMismatch`, `StructuralSlotNeedsStructuralEdit`
  and `NotStructuralSlot` hold a slot and no node
  (`crates/editor-core/src/edit.rs`). The first is re-said by the field it
  was typed in (`pane::properties::standing_words`), and nobody meets the
  other two in the viewer.
- the load door's three (`crates/editor-core/src/persist/check.rs`):
  they are said of a file that no document was made from.

A refusal that a node has no such slot (`NoSuchSlot`,
`SlotUnitFault::NoExpression`) says the address by right: there is no row
to call it by.
