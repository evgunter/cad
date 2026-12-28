---
id: a-frame-mates-corner-on-its-axis-is-refused-without-saying-so
kind: issue
title: a frame mate whose corner lies on its axis is refused as a pose that did not evaluate
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

In the placement editor, a frame mate given an edge and one of that
edge's own ends has no `x` direction. The draft is held with this:

> the copy would not stand: constraint #85 of a node not in this
> document's `on` pose did not evaluate, so the bundle is not folded.
> Recourse: repair the pose's definition, or what it reads

It does not say that the corner lies on the axis, which the kernel's own
refusal does (`PoseConstruction::Through` in `crates/editor-core/src/pose.rs`:
"the point lies on the axis. Recourse: read a point off the axis"). It
also calls the placement being edited "a node not in this document".

Seen through the session's door on two blocks (PR 11086's lane), with the
front edge and its left end picked on each.

## A way

A flag and a pivot ask the evaluator about their two picks before the
draft is offered, and say its refusal on the row
(`MateSideView::none_beside` in `crates/viewer/src/placement.rs`, by
`pncad::select::entity_pose_beside`). That read has no arm for a frame off
an edge and a vertex. With one, a frame would go the same way.
