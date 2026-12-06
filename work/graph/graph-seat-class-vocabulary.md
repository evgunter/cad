---
id: graph-seat-class-vocabulary
kind: unit
title: graph: lift world::reads_as_body into a viewer seat-class vocabulary (material / shape / reference)
status: dispatched
opened: 2026-12-05
priority: P1
cost: E
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/seat-class-and-model
---


Design: PR 8380 (G6) and `log.md` 2026-12-05.

Lift `world::reads_as_body` (`crates/viewer/src/world.rs`) into a small
viewer vocabulary module that classes every `OperandSlot` seat as
**material** (a body taken whole: operands, a one-input operation's
body including a blend's or shell's `Selection`/`Open` seat, a
placement's source), **shape** (a profile, section or path the node is
built from) or **reference** (a position read off something: a face, a
frame, a plane, a side, a measure's references). One exhaustive match,
no wildcard, so a new `OperandSlot` variant cannot compile unclassed.
Its module doc says the classes restate what DESIGN `[operations]` says
each seat reads (a reading of the document, not a styling choice), and
that it moves to editor-core if a second client needs it.

`world`'s hiding rule reads `material` only, behaviour unchanged. No
copy of the old table remains in `world.rs`. No editor-core edit.
Review: single (STYLE), Opus 5.5 (sitting is Opus-only).
