---
id: a-refusal-calls-a-lofts-height-section-2-slide
kind: issue
title: a refusal of a loft's height calls it section 2 slide, where the row it is typed in says height
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---


## Finding

Found by `ux/small-ends`'s sweep for
`a-lofts-height-is-labelled-section-2-station-slide-1`. Properties names a
loft's station rows by what the number is (`Node::slot_label`,
`crates/editor-core/src/node.rs`: `height`, `section 3 height`, `slide along
x`). A refusal that names the slot has no node at hand and renders
`SlotId::label`, which says `section 2 slide`: the hit list of those
sentences is `work/doors/a-refusal-naming-a-value-slot-drops-its-axis.md`,
the same gap at a placement's value slots.

The same sentences call a slot `structural`
(`crates/editor-core/src/edit.rs`, `crates/editor-core/src/range.rs`) where
the row now says `whole number`.

**Done when** a refusal that names a loft's height calls it what its row
does. One fix can close both rows.

## Closed (2026-12-24)

PR 10235. A refusal calls a slot what its row is called, wherever the sentence has the node.
