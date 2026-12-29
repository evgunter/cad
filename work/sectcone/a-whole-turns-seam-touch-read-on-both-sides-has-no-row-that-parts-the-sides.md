---
id: a-whole-turns-seam-touch-read-on-both-sides-has-no-row-that-parts-the-sides
kind: issue
title: A whole turn's seam touch is read on both sides of the seam, and no row has a seam whose two sides read differently against the face
status: open
opened: 2026-12-29
priority: P3
cost: E
---



Filed by the plane-cylinder-own-region unit (PR 12113).

`crates/topo/src/boolean/face_reading.rs` `face_crossings`, the arm for a touch at an end of the span: PR 12113 reads the touch's in-band arc on every copy of the turn (`−P`, `0`, `+P`), so at a whole turn's seam both sides of the seam are read, and not only the side the pose's parameter copy lands on. No row parts the two readings: under the mutant `one-copy` (the pose's copy alone, as before the PR) every row the PR ran stays green, because with `stretch_reading::at_both_ends` both sides of the bosses rows' seam read off the face, whichever side is read.

The row that would part them: a whole turn whose seam touches a curved face whose trim holds the stretch on one side of the seam and not the other (a rim tangent to a wall face at a point of the face's boundary, the face lying to one side). Read on one copy, the pose may read the side off the face and take the touch as the end's; read on both, the side on the face is a touch the face holds, `FaceMeeting::TouchOnFace`.

## Done when

A row builds that pose, in both orders and turned, and refuses or builds as the face holds it, and the `one-copy` mutant turns it red.
