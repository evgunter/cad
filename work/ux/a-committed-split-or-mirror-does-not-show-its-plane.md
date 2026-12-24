---
id: a-committed-split-or-mirror-does-not-show-its-plane
kind: issue
title: a committed split or mirror does not show its plane, when it is selected or while its plane is re-picked, where a revolve shows its axis
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

Found sweeping for siblings of
`split-and-mirror-do-not-draw-the-plane-they-take`: the tools now draw the
plane that they hold, and the feature they make shows nothing of it.

Driven (`examples/drive.rs`, 1280×700): an extruded step, `Combine` >
`Split tool…`, a face picked, `Commit split`. `Split 1` is then the
selection. Its properties say `tool: Extrude`, which names the node and not
the face, and nothing in the picture says where the cut is. A mirror takes
its plane by the same role and is the same by reading (`frame_marks`,
`crates/viewer/src/pane/viewport.rs`, draws a plane only for an open tool
or a mate row).

A selected revolve does show its axis (`revolve_axes`,
`crates/viewer/src/sketch.rs`). A circular pattern does not show the axis
that it turns about, by the same reading.

## Fix

`marks::plane_across` draws a plane across a body. What it needs is the
plane and the body of the *landed* node: the plane bound from the node's
own `tool` read (`editor_core::eval::bound_pose`), and the reach of what the
split took, which the picture no longer draws once its halves are placed.

## Merged from `a-re-picked-plane-is-not-drawn` (2026-12-24)

Nor is it drawn while it is being changed. On a committed split, `Reads (…)`
> `Re-pick tool…` on its `tool:` marks the face that it holds and draws no
plane, for the face held or for one hovered, because `frame_marks` asks
`Tools::plane_seats`, which answers for the split and the mirror tools only.
That re-pick holds a `PlaneSeat` (`Repicking::Plane`,
`crates/viewer/src/combine.rs`) with no body beside it, so the body is read
off the node; `DocSession::plane_taken` and `marks::plane_across` then draw
it. A re-pick of a frame or an axis draws as a mate's does (`marks::given`).
