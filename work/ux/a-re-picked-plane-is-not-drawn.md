---
id: a-re-picked-plane-is-not-drawn
kind: issue
title: the re-pick tool does not draw the plane, axis or frame it holds, where the split, mirror and placement tools do
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: M
---

## Finding

Found sweeping for siblings of
`split-and-mirror-do-not-draw-the-plane-they-take`.

On a committed split, `Reads (…)` > `Re-pick tool…` on its `tool:` marks the
face that it holds and draws no plane, for the face held or for one hovered.
The split tool, which it stands in for, draws the plane across the body for
both. `frame_marks` (`crates/viewer/src/pane/viewport.rs`) takes the re-pick
tool's face for its mark and asks `Tools::plane_seats` for the plane, which
answers for the split and the mirror only.

## Fix

A re-pick of their `tool` slot holds a `PlaneSeat`
(`Repicking::Plane`, `crates/viewer/src/combine.rs`) with no body beside it, so
the body is read off the node. `DocSession::plane_taken` and
`marks::plane_across` then draw it. A re-pick of a frame or an axis draws as a
mate's does (`marks::given`).

## Closed (2026-12-24, tracker clean-up): merged into `a-committed-split-or-mirror-does-not-show-its-plane`

Both are a committed split or mirror whose plane is not drawn, at rest
and under the re-pick tool, and both are answered by
`marks::plane_across` in `frame_marks`. The finding is carried there.
