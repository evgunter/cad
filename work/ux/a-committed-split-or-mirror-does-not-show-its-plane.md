---
id: a-committed-split-or-mirror-does-not-show-its-plane
kind: issue
title: a committed split or mirror does not show the plane it cut or reflected along when it is selected, where a revolve shows its axis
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
