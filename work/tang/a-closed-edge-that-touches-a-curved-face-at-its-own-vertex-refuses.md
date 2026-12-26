---
id: a-closed-edge-that-touches-a-curved-face-at-its-own-vertex-refuses
kind: issue
title: A whole circle that touches a curved face at its own vertex refuses, where one with its vertex elsewhere builds
status: open
opened: 2026-12-26
---


## What

A ball of radius 2 centred at height 1.5 rests in the hole of a torus (major radius 2, minor 0.5), and touches it along a circle.

| The torus | The ops |
|---|---|
| two faces, one of its parallels on the circle | build |
| one face, its vertex off the circle | build |
| one face, its vertex on the circle | refuse `CurvedPierceUnsupported`, all of them |

In the last, the torus's meridian is a whole circle that touches the ball at its own vertex, where the edge starts and ends. The touch in the middle of such an edge is read, and so is one at the end of an open arc.

Pinned in `crates/sweep/tests/a_donut_touching_a_plane_on_its_seams.rs` (`a_touch_on_a_curved_face_answers_as_one_beside_the_edge`). Only the curved lane was measured to refuse it: the same torus standing on a plate with its vertex on the touch builds.

## What a fix owes

Which reader refuses has not been traced. The candidates are the `CurvedPierceUnsupported` sites of `crates/topo/src/boolean/reduce.rs`.
