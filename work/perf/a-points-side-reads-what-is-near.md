---
id: a-points-side-reads-what-is-near
kind: unit
title: a question about one point reads every face of the solid
status: closed
opened: 2026-12-24
priority: P0
cost: H
branch: perf/a-points-side-reads-what-is-near
parent: a-chain-of-cuts-re-checks-the-whole-body-at-every-cut
closed: 2026-12-25
pr: 10657
---

One more through-hole in a plate asks 8 questions "is this point inside
that solid": two section polygons, each read from both operands, each by
its two loops. Every one read every face, to size its ray, to ask whether
the point is on it, and to cross it.

Measured with callgrind on main `57c4f8391`, one thread, assertions off:
at 99 holes the 8 questions are 362M of the cut's 2,452M instructions,
15%, and they grow linearly with the holes.

A finished body now holds its faces' boxes and the reach of all of them
(`crates/topo/src/face_boxes.rs`, `HeldBoxes`), made when a search first
asks. The boolean's crossing sweep and its point-in-solid questions start
there. A question reads the faces whose box holds its point, the rings of
such a face whose box does, and the faces that its rays meet.

After, against main `5c8936484`: the point questions of the 99-hole cut
go from 247M instructions to 9.3M, and the cut from 1,698M to 1,440M.
Boxing the faces of the two operands is 23M of that. What of the questions
still grows with the holes is the walk of a cap's own loops, cheap for
each, and a ray that runs along a row
(`a-ray-reads-every-face-on-its-line-past-its-answer`).
